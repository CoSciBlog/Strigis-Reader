//! Index paths without opening documents. Preview requests store thumbnails only.
//! Reader and explicit offline requests share the same validation and cache.
pub(crate) mod offline;
pub(crate) use super::preview::Sidecars;
use super::{Entry, Failure, Result, Storage, Transfer, id, load};
use crate::{
    catalog::{self, Catalog},
    formats::{Embedded, Metadata, MetadataProvider},
    maintenance::ensure_private,
};
use rusqlite::{Connection, OptionalExtension, params};
use std::{fs::File, io::Seek};

/// Return the existing file ID for a known path, or None for a new file.
pub fn index(
    tx: &rusqlite::Transaction<'_>,
    library: &str,
    source: &str,
    folder: &str,
    item: &Entry,
    generation: &str,
) -> Result<Option<String>> {
    let path = format!("remote:{folder}{}", item.name);
    let prior = tx
        .prepare_cached(
            "SELECT r.file, r.stamp, r.size, f.fingerprint LIKE 'pending:%'
         FROM file_references r JOIN files f ON f.id=r.file WHERE r.source=? AND r.locator=?",
        )?
        .query_row(params![source, path], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, i64>(1)?,
                r.get::<_, i64>(2)?,
                r.get::<_, bool>(3)?,
            ))
        })
        .optional()?;
    if let Some((file, stamp, size, pending)) = prior {
        let changed = (stamp != 0 && item.stamp != 0 && stamp != item.stamp)
            || (size >= 0 && item.size >= 0 && size != item.size);
        if pending || !changed {
            tx.prepare_cached("UPDATE file_references SET generation=?,missing=0,stamp=?,size=? WHERE source=? AND locator=?")?.execute(params![generation,item.stamp,item.size,source,path])?;
            if pending && changed {
                tx.prepare_cached("DELETE FROM covers WHERE manual=0 AND book=(SELECT book FROM editions e JOIN files f ON f.edition=e.id WHERE f.id=?)")?.execute([&file])?;
            }
            if pending && item.size != size {
                tx.prepare_cached("UPDATE files SET size=? WHERE id=?")?
                    .execute(params![item.size, file])?;
            }
            return Ok(Some(file));
        }
        // A new revision must never inherit an old file's positions or annotations.
        tx.prepare_cached("DELETE FROM file_references WHERE source=? AND locator=?")?
            .execute(params![source, path])?;
    }
    let (stem, ext) = item.name.rsplit_once('.').ok_or(super::LIST)?;
    let data = Metadata {
        title: if stem.trim().is_empty() {
            item.name.clone()
        } else {
            stem.into()
        },
        ..Metadata::default()
    };
    let (book, edition, file) = (id(), id(), id());
    tx.prepare_cached("INSERT INTO books(id,library) VALUES(?,?)")?
        .execute(params![book, library])?;
    tx.prepare_cached("INSERT INTO editions VALUES(?,?,'')")?
        .execute(params![edition, book])?;
    tx.prepare_cached("INSERT INTO files VALUES(?,?,?,?,?,?,'','',?)")?
        .execute(params![
            file,
            library,
            edition,
            format!("pending:{file}"),
            ext.to_ascii_uppercase(),
            item.size,
            serde_json::json!(data).to_string()
        ])?;
    tx.prepare_cached("UPDATE books SET preferred=? WHERE id=?")?
        .execute(params![file, book])?;
    tx.prepare_cached("INSERT INTO file_references VALUES(?,?,?,?,?,?,?,0,?)")?
        .execute(params![
            source, path, file, folder, item.name, item.stamp, item.size, generation
        ])?;
    Ok(None)
}

/// Reuse the directory listing during an explicit scan. Only reload previews
/// already requested by the user. Unseen books keep their lazy loading policy.
/// Offline copies supply embedded artwork except for PDF and plain text.
pub fn reload_preview(
    db: &mut Connection,
    provider: &mut dyn super::Folder,
    siblings: &mut Sidecars<'_>,
    item: &Entry,
    file: &str,
) -> Result<bool> {
    let target: Option<(String, String)> = db
        .prepare_cached(
            "SELECT b.id,f.format FROM files f JOIN editions e ON e.id=f.edition
         JOIN books b ON b.id=e.book AND b.preferred=f.id
         WHERE f.id=? AND EXISTS(SELECT 1 FROM covers WHERE book=b.id AND manual=0)
         AND NOT EXISTS(SELECT 1 FROM covers WHERE book=b.id AND manual=1)
         AND (f.format IN ('PDF','TXT') OR NOT EXISTS(
             SELECT 1 FROM file_references WHERE file=f.id
             AND missing=0 AND locator NOT LIKE 'remote:%' AND locator NOT LIKE 'network:%'))",
        )?
        .query_row([file], |r| Ok((r.get(0)?, r.get(1)?)))
        .optional()?;
    let Some((book, format)) = target else {
        return Ok(false);
    };
    let sidecar = siblings.find(&item.name);
    let jpeg =
        super::preview::thumbnail(provider, item, sidecar, &format)?.ok_or(Failure("image"))?;
    // Manual rescans hold the catalog writer. Keep the last good JPEG until
    // a replacement has decoded, outside any SQLite transaction.
    let tx = db.transaction()?;
    catalog::store_artwork(&tx, &book, &jpeg, false)?;
    tx.commit()?;
    Ok(true)
}

// Keep user edits, progress and previously downloaded files even after disconnect.
fn prune(db: &Connection, source: &str) -> Result<()> {
    db.execute("DELETE FROM books WHERE id IN (
        SELECT e.book FROM file_references r JOIN files f ON f.id=r.file JOIN editions e ON e.id=f.edition
        WHERE r.source=? AND r.missing=1 AND f.fingerprint LIKE 'pending:%'
        AND NOT EXISTS(SELECT 1 FROM editions x WHERE x.book=e.book AND x.id<>e.id)
        AND NOT EXISTS(SELECT 1 FROM metadata WHERE book=e.book)
        AND NOT EXISTS(SELECT 1 FROM covers WHERE book=e.book AND manual=1)
        AND NOT EXISTS(SELECT 1 FROM favorites WHERE book=e.book)
        AND NOT EXISTS(SELECT 1 FROM members WHERE book=e.book)
        AND NOT EXISTS(SELECT 1 FROM reading_progress WHERE book=e.book)
        AND NOT EXISTS(SELECT 1 FROM annotations WHERE book=e.book)
        AND NOT EXISTS(SELECT 1 FROM reading_sessions WHERE book=e.book)
        AND NOT EXISTS(SELECT 1 FROM cloud_samples WHERE book=e.book))", [source])?;
    Ok(())
}

pub fn reconcile(
    db: &mut Connection,
    source: &str,
    generation: &str,
    recursive: bool,
) -> Result<()> {
    let tx = db.transaction()?;
    tx.execute("UPDATE file_references SET missing=1 WHERE source=? AND locator LIKE 'remote:%' AND generation<>? AND (? OR folder='')",
        params![source,generation,recursive])?;
    prune(&tx, source)?;
    tx.commit()?;
    Ok(())
}

pub fn forget(db: &Connection, source: &str) -> Result<()> {
    db.execute(
        "UPDATE file_references SET missing=1 WHERE source=? AND locator LIKE 'remote:%'",
        [source],
    )?;
    prune(db, source)?;
    db.execute(
        "DELETE FROM file_references WHERE source=? AND locator LIKE 'remote:%'",
        [source],
    )?;
    Ok(())
}

struct Remote {
    book: String,
    file: String,
    source: String,
    library: String,
    folder: String,
    name: String,
    size: i64,
    stamp: i64,
    generation: String,
    fingerprint: String,
    format: String,
}

impl Remote {
    fn lookup(db: &Connection, book: &str, file: &str) -> Result<Option<Self>> {
        db.query_row(
        "SELECT r.source,f.library,r.folder,r.name,r.size,r.stamp,r.generation,f.fingerprint,f.format
         FROM file_references r JOIN network_folders n ON n.source=r.source
         JOIN files f ON f.id=r.file JOIN editions e ON e.id=f.edition
         WHERE f.id=? AND e.book=? AND r.missing=0 AND r.locator LIKE 'remote:%' LIMIT 1",
        [file,book], |r| Ok(Remote {book:book.into(),file:file.into(),source:r.get(0)?,library:r.get(1)?,folder:r.get(2)?,name:r.get(3)?,
            size:r.get(4)?,stamp:r.get(5)?,generation:r.get(6)?,fingerprint:r.get(7)?,format:r.get(8)?}))
        .optional().map_err(Into::into)
    }

    fn same_version(&self, other: &Self) -> bool {
        // A refresh assigns a new scan generation even to unchanged files.
        self.source == other.source
            && self.folder == other.folder
            && self.name == other.name
            && self.size == other.size
            && self.stamp == other.stamp
            && self.fingerprint == other.fingerprint
    }

    // Re-resolve components from the configured root as needed. In particular, SAF
    // document IDs cannot be constructed by concatenating display names.
    fn listing(
        &self,
        provider: &mut dyn super::Folder,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Vec<Entry>> {
        let direct = provider.directory(&self.folder)?;
        let folders = if direct.is_some() { "" } else { &self.folder };
        let mut path = direct.unwrap_or_else(|| provider.root());
        for name in folders.split_terminator('/') {
            if cancelled() {
                return Err(Failure("cancelled"));
            }
            super::component(name)?;
            let items = provider.list(&path)?;
            if items.len() > super::PAGE_LIMIT {
                return Err(super::LIMIT);
            }
            let mut candidates = items.into_iter().filter(|e| e.name == name && e.directory);
            path = candidates.next().ok_or(Failure("changed"))?.locator;
            if candidates.next().is_some() {
                return Err(super::LIST);
            }
        }
        if cancelled() {
            return Err(Failure("cancelled"));
        }
        let items = provider.list(&path)?;
        if items.len() > super::PAGE_LIMIT {
            return Err(super::LIMIT);
        }
        Ok(items)
    }

    fn check_entry(&self, item: &Entry) -> Result<()> {
        super::component(&self.name)?;
        if item.directory
            || item.name != self.name
            || (self.stamp != 0 && item.stamp != 0 && self.stamp != item.stamp)
            || (self.size >= 0 && item.size >= 0 && self.size != item.size)
        {
            return Err(Failure("changed"));
        }
        Ok(())
    }

    fn resolve(
        &self,
        provider: &mut dyn super::Folder,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<(Entry, Option<Entry>)> {
        let items = self.listing(provider, cancelled)?;
        let mut candidates = items.iter().filter(|e| e.name == self.name && !e.directory);
        let item = candidates.next().ok_or(Failure("changed"))?;
        if candidates.next().is_some() {
            return Err(super::LIST);
        }
        self.check_entry(item)?;
        Ok((
            item.clone(),
            Sidecars::new(&items).find(&item.name).cloned(),
        ))
    }
}

fn existing(db: &Connection, book: &str) -> Result<Option<Vec<u8>>> {
    Ok(db
        .query_row(
            "SELECT jpeg FROM covers WHERE book=? ORDER BY manual DESC LIMIT 1",
            [book],
            |r| r.get(0),
        )
        .optional()?)
}

pub fn preview(
    db: &mut Connection,
    storage: &dyn Storage,
    book: &str,
    file: &str,
) -> Result<Option<Vec<u8>>> {
    if let Some(bytes) = existing(db, book)? {
        return Ok(Some(bytes));
    }
    let Some(remote) = Remote::lookup(db, book, file)? else {
        return Ok(None);
    };
    let mut provider = load(db, storage, &remote.library, &remote.source)?;
    let (item, sidecar) = remote.resolve(&mut *provider, &|| false)?;
    let Some(jpeg) =
        super::preview::thumbnail(&mut *provider, &item, sidecar.as_ref(), &remote.format)?
    else {
        return Ok(None);
    };

    // Never hold a write lock over network I/O. Ignore late responses if a
    // refresh, disconnect, reader download or manual cover won the race.
    let tx = db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
    if let Some(bytes) = existing(&tx, book)? {
        return Ok(Some(bytes));
    }
    if !tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM books WHERE id=? AND preferred=?)",
        [book, file],
        |r| r.get::<_, bool>(0),
    )? || !Remote::lookup(&tx, book, file)?.is_some_and(|latest| remote.same_version(&latest))
    {
        return Ok(None);
    }
    catalog::store_artwork(&tx, book, &jpeg, false)?;
    tx.commit()?;
    Ok(Some(jpeg))
}

pub fn fetch(
    catalog: &Catalog,
    storage: &dyn Storage,
    db: &mut Connection,
    book: &str,
    file: &str,
    cancelled: &dyn Fn() -> bool,
) -> Result<(File, u64)> {
    // A startup scan holds this lock only while committing an entry.
    let scanning = {
        let report = catalog.progress.lock().unwrap();
        report.busy && report.startup
    };
    let _guard = if scanning {
        catalog.writer.lock().map_err(|_| Failure("busy"))?
    } else {
        catalog.writer.try_lock().map_err(|_| Failure("busy"))?
    };
    let remote = Remote::lookup(db, book, file)?.ok_or(Failure("access"))?;
    let mut provider = load(db, storage, &remote.library, &remote.source)?;
    let (item, _) = remote.resolve(&mut *provider, cancelled)?;
    remote.download(catalog, storage, db, &mut *provider, &item, cancelled)
}

impl Remote {
    fn download(
        &self,
        catalog: &Catalog,
        storage: &dyn Storage,
        db: &mut Connection,
        provider: &mut dyn super::Folder,
        item: &Entry,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<(File, u64)> {
        let (book, file) = (self.book.as_str(), self.file.as_str());
        let limit = crate::reader::file_limit(&self.format);
        let dir = catalog.network_cache();
        ensure_private(&dir)?;
        let mut tmp = tempfile::Builder::new()
            .prefix(".strigis-")
            .rand_bytes(16)
            .suffix(".part")
            .tempfile_in(&dir)?;
        let mut budget = limit.min(super::FILE_LIMIT);
        let expected = if item.size >= 0 { item.size } else { self.size };
        if expected > budget as i64 {
            return Err(Failure("limit"));
        }
        if cancelled() {
            return Err(Failure("cancelled"));
        }
        let policy = super::policy::Policy::read(db)?;
        policy.check(storage, &dir, expected.max(0) as u64)?;
        policy.quota(db, &self.library, expected.max(0) as u64)?;
        let mut check = policy.monitor(storage, &dir);
        let mut monitor = |bytes| {
            check(bytes)?;
            catalog.progress.lock().unwrap().transferred(bytes);
            Ok(())
        };
        let mut transfer = Transfer::new(&mut tmp, cancelled, &mut budget, expected)?;
        transfer.monitor = Some(&mut monitor);
        provider.fetch(&item.locator, &mut transfer)?;
        let fp = crate::scan::fingerprint(transfer.digest);
        let size = tmp.as_file().metadata()?.len();
        if size == 0 || (expected >= 0 && expected as u64 != size) {
            return Err(super::IO);
        }
        if !self.fingerprint.starts_with("pending:")
            && self.fingerprint.split(':').next() != Some(&fp)
        {
            return Err(Failure("changed"));
        }
        tmp.rewind()?;
        let publication = Embedded
            .inspect(tmp.as_file_mut(), &self.name)
            .map_err(Failure)?;
        if publication.format != self.format {
            return Err(Failure("invalid"));
        }
        crate::reader::validate_download(tmp.reopen()?, publication.format, size)
            .map_err(Failure)?;
        if cancelled() {
            return Err(Failure("cancelled"));
        }
        let tx = db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        // Transfers can overlap. Recheck the version and limits in the serialized commit.
        if !Remote::lookup(&tx, book, file)?.is_some_and(|latest| self.same_version(&latest))
            || (self.fingerprint.starts_with("pending:")
                && !crate::sync::matches_listing(&tx, file, &fp)?)
        {
            return Err(Failure("changed"));
        }
        let current = super::policy::Policy::read(&tx)?;
        current.check(storage, &dir, 0)?;
        current.quota(&tx, &self.library, size)?;
        let (group, work) = crate::scan::identity(&publication.data);
        // Identical paths from distinct sources may already have independent user
        // data. Preserve their IDs and expose only one canonical digest to sync.
        let duplicate: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM files WHERE library=? AND fingerprint=? AND id<>?)",
            params![self.library, fp, file],
            |r| r.get(0),
        )?;
        let identity = if duplicate {
            format!("{fp}:{file}")
        } else {
            fp.clone()
        };
        tx.execute(
            "UPDATE files SET fingerprint=?, size=?, grouping_key=?, work_key=?, metadata=? WHERE id=?",
            params![
                identity,
                size as i64,
                group,
                work,
                serde_json::json!(publication.data).to_string(),
                file
            ],
        )?;
        tx.execute(
            "UPDATE editions SET identifier=? WHERE id=(SELECT edition FROM files WHERE id=?)",
            params![publication.data.identifier, file],
        )?;
        catalog::index(&tx, book)?;
        if let Some(bytes) = publication.cover {
            match catalog::artwork(&tx, book, &bytes, false) {
                Err(Failure("image")) => crate::log("warn", "cover.failed"),
                other => other?,
            }
        }
        tx.execute(
            "INSERT OR REPLACE INTO file_references VALUES(?,?,?,?,?,?,?,0,?)",
            params![
                self.source,
                format!("cache:{fp}:{file}"),
                file,
                self.folder,
                self.name,
                item.stamp,
                size as i64,
                self.generation
            ],
        )?;
        tmp.as_file().sync_all()?;
        if cancelled() {
            return Err(Failure("cancelled"));
        }
        let mut input = tmp.persist(dir.join(&fp)).map_err(|e| e.error)?;
        input.rewind()?;
        tx.commit()?;
        crate::log("info", "network.cached");
        Ok((input, size))
    }
}

pub fn evict_finished(catalog: &Catalog, db: &mut Connection, book: &str) -> Result<()> {
    let _guard = catalog.writer.lock().map_err(|_| Failure("busy"))?;
    let tx = db.transaction()?;
    let cached = tx
        .prepare(
            "SELECT r.source,r.locator FROM reusable_cache r JOIN files f ON f.id=r.file
         JOIN editions e ON e.id=f.edition JOIN libraries l ON l.id=f.library
         JOIN reading_progress p ON p.book=e.book
         WHERE e.book=? AND p.status='finished' AND l.evict_finished=1",
        )?
        .query_map([book], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    remove_cached(catalog, tx, cached)
}

pub fn cleanup(catalog: &Catalog, db: &mut Connection) -> Result<()> {
    let tx = db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
    let policy = super::policy::Policy::read(&tx)?;
    let mut totals = std::collections::HashMap::new();
    for lib in policy.limits.keys() {
        totals.insert(lib.clone(), super::policy::usage(&tx, lib)?);
    }
    let mut cached = vec![];
    {
        let mut stmt=tx.prepare("SELECT library,source,locator,size,accessed<=unixepoch()-?*86400 FROM reusable_cache ORDER BY accessed,locator")?;
        let mut rows = stmt.query([policy.days])?;
        while let Some(row) = rows.next()? {
            let library: String = row.get(0)?;
            let limit = policy.limit(&library);
            let used = totals.entry(library).or_insert(0);
            if (limit > 0 && *used > limit) || (policy.days > 0 && row.get::<_, bool>(4)?) {
                *used = used.saturating_sub(row.get::<_, i64>(3)?.max(0) as u64);
                cached.push((row.get(1)?, row.get(2)?));
            }
        }
    }
    remove_cached(catalog, tx, cached)
}

fn remove_cached(
    catalog: &Catalog,
    tx: rusqlite::Transaction<'_>,
    cached: Vec<(String, String)>,
) -> Result<()> {
    for (source, locator) in cached {
        let fp = locator[6..].split(':').next().ok_or(Failure("invalid"))?;
        if fp.len() != 64 || !fp.bytes().all(|c| c.is_ascii_hexdigit()) {
            return Err(Failure("invalid"));
        }
        tx.execute(
            "DELETE FROM file_references WHERE source=? AND locator=?",
            params![source, locator],
        )?;
        let shared:bool = tx.query_row("SELECT EXISTS(SELECT 1 FROM file_references WHERE locator GLOB ? AND locator GLOB 'cache:*')",
            [format!("cache:{fp}:*")],|r|r.get(0))?;
        if !shared {
            let dir = catalog.network_cache();
            ensure_private(&dir)?;
            match std::fs::remove_file(dir.join(fp)) {
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e.into()),
                _ => (),
            }
        }
        crate::log("info", "network.evicted");
    }
    tx.commit()?;
    Ok(())
}
