mod covers;

use crate::{
    catalog::{self, Catalog, Failure, Mode, Result, id},
    formats::{Embedded, Metadata, MetadataProvider},
    log, network,
    storage::{Entry, Storage},
};
use rusqlite::{Connection, OptionalExtension, params};
use serde::Serialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::HashSet,
    io::{Read, Seek, Write},
    sync::atomic::Ordering,
};
use tempfile::NamedTempFile;

// Bound writer lock time and pending work, including during automatic refresh.
const SCAN_BATCH: usize = 128;
const LOCAL_BATCH: usize = 32;
const MAX_FOLDER_BYTES: usize = 16 * 1024;

#[derive(Default, Serialize, Clone)]
pub struct Progress {
    pub busy: bool,
    pub startup: bool,
    #[serde(rename = "downloadTotal", skip_serializing_if = "Option::is_none")]
    download_total: Option<usize>,
    received: u64,
    retries: usize,
    cancelled: bool,
    visited: usize,
    added: usize,
    duplicates: usize,
    unchanged: usize,
    invalid: usize,
    unsupported: usize,
    denied: usize,
    failed: usize,
    missing: i64,
    reloaded: usize,
    artwork: usize,
    #[serde(rename = "networkError", skip_serializing_if = "Option::is_none")]
    network_error: Option<&'static str>,
}

struct PendingFile {
    entry: Entry,
    fp: String,
    size: i64,
    publication: Option<crate::formats::Publication>,
    existing: Option<String>,
}

struct Root {
    key: String,
    uri: String,
    folder: bool,
    copy: bool,
}
struct Scan<'a> {
    state: &'a Catalog,
    db: &'a mut Connection,
    storage: &'a dyn Storage,
    lib: &'a str,
    generation: String,
    recursive: bool,
    expected: Option<String>,
    report: Progress,
}

/// Share the scan queue, progress channel and cancellation without opening
/// a reading session or modifying the source's scan generation.
impl Progress {
    pub fn transferred(&mut self, bytes: u64) {
        if self.busy && self.download_total.is_some() {
            self.received += bytes
        }
    }
}
pub fn cache_files(
    state: &Catalog,
    db: &Connection,
    storage: &dyn Storage,
    library: &str,
    files: &[network::cache::offline::Selection],
) -> Result<Value> {
    use std::sync::atomic::{AtomicBool, AtomicUsize};
    let policy = network::policy::Policy::read(db)?;
    let next = AtomicUsize::new(0);
    let halt = AtomicBool::new(false);
    let cancelled = || state.cancel.load(Ordering::Relaxed);
    state.cancel.store(false, Ordering::Relaxed);
    *state.progress.lock().unwrap() = Progress {
        busy: true,
        download_total: Some(files.len()),
        ..Default::default()
    };
    log("info", "network.started");
    // Each worker owns a database connection and a reusable provider. No SQLite
    // transaction spans a transfer. The scanner guard excludes source removal.
    let worker = || -> Result<()> {
        let mut db = crate::database::open(&state.path)?;
        let mut batch = None;
        while !cancelled() && !halt.load(Ordering::Relaxed) {
            let Some(target) = files.get(next.fetch_add(1, Ordering::Relaxed)) else {
                break;
            };
            let mut attempt = 0;
            let result = loop {
                let result = network::cache::offline::Batch::cache(
                    &mut batch, state, storage, &mut db, library, target, &cancelled,
                );
                if attempt >= policy.retries
                    || !matches!(
                        result,
                        Err(Failure(
                            "networkIo"
                                | "networkFolder"
                                | "networkSmb"
                                | "driveFolder"
                                | "busy"
                                | "io"
                        ))
                    )
                {
                    break result;
                }
                batch = None;
                state.progress.lock().unwrap().retries += 1;
                for _ in 0..(5 << attempt) {
                    if cancelled() || halt.load(Ordering::Relaxed) {
                        return Ok(());
                    }
                    std::thread::sleep(std::time::Duration::from_millis(100));
                }
                attempt += 1;
            };
            let mut report = state.progress.lock().unwrap();
            match result {
                Ok(true) => report.added += 1,
                Ok(false) => report.unchanged += 1,
                Err(Failure("cancelled")) => {
                    report.cancelled = true;
                    break;
                }
                Err(Failure(code)) => {
                    report.failed += 1;
                    report.network_error = Some(code);
                    log("warn", "network.failed");
                    if !matches!(
                        code,
                        "invalid"
                            | "changed"
                            | "limit"
                            | "fileLimit"
                            | "unsupported"
                            | "access"
                            | "archive"
                            | "drm"
                    ) {
                        halt.store(true, Ordering::Relaxed);
                    }
                }
            }
            report.visited += 1;
        }
        Ok(())
    };
    let result = std::thread::scope(|scope| {
        let tasks = (0..policy.parallel.min(files.len()))
            .map(|_| scope.spawn(worker))
            .collect::<Vec<_>>();
        let mut result = Ok(());
        for task in tasks {
            result = result.and(task.join().unwrap_or(Err(Failure("io"))));
        }
        result
    });
    let mut report = state.progress.lock().unwrap();
    report.busy = false;
    report.cancelled |= cancelled();
    result?;
    Ok(json!(*report))
}

pub fn start(
    state: &Catalog,
    db: &mut Connection,
    storage: &dyn Storage,
    lib: &str,
    mode: Mode,
    expected: Option<String>,
) -> Result<Value> {
    run_scans(state, db, storage, std::iter::once(lib), mode, expected)
}

pub fn refresh_libraries(
    state: &Catalog,
    db: &mut Connection,
    storage: &dyn Storage,
    libraries: &[String],
    rescan: bool,
) -> Result<Value> {
    run_scans(
        state,
        db,
        storage,
        libraries.iter().map(String::as_str),
        if rescan { Mode::Rescan } else { Mode::Refresh },
        None,
    )
}

// Keep one progress report and cancellation flag across the entire batch.
fn run_scans<'a>(
    state: &Catalog,
    db: &mut Connection,
    storage: &dyn Storage,
    libraries: impl Iterator<Item = &'a str>,
    mode: Mode,
    expected: Option<String>,
) -> Result<Value> {
    db.pragma_update(None, "synchronous", "NORMAL")?;
    // This connection is scoped to the scan. Let SQLite keep the hot index
    // pages of large collections in memory instead of cycling the default cache.
    db.pragma_update(None, "cache_size", -8192)?;
    state.cancel.store(false, Ordering::Relaxed);
    let mut report = Progress {
        busy: true,
        startup: mode == Mode::Startup,
        ..Default::default()
    };
    *state.progress.lock().unwrap() = report.clone();
    log("info", "scan.started");
    let _timer = crate::diagnostics::performance::time("scan");
    let result: Result<()> = (|| {
        for lib in libraries {
            let (recursive, copy): (bool, bool) = db.query_row(
                "SELECT recursive,copy FROM libraries WHERE id=?",
                [lib],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )?;
            let mut scan = Scan {
                state,
                db,
                storage,
                lib,
                generation: id(),
                recursive,
                expected: expected.clone(),
                report: std::mem::take(&mut report),
            };
            let result = scan.run(mode.clone(), copy);
            report = scan.report;
            result?;
            if report.cancelled {
                break;
            }
        }
        Ok(())
    })();
    report.busy = false;
    *state.progress.lock().unwrap() = report.clone();
    log(
        "info",
        if result.is_err() {
            "scan.failed"
        } else if report.cancelled {
            "scan.cancelled"
        } else {
            "scan.finished"
        },
    );
    result?;
    Ok(json!(report))
}

impl<'a> Scan<'a> {
    fn entry_guard(&self) -> Result<Option<std::sync::MutexGuard<'a, ()>>> {
        if !self.report.startup {
            return Ok(None);
        }
        let guard = self.state.writer.lock().map_err(|_| Failure("busy"))?;
        self.check()?;
        Ok(Some(guard))
    }

    fn publish(&self) {
        *self.state.progress.lock().unwrap() = self.report.clone()
    }
    fn check(&self) -> Result<()> {
        if self.state.cancel.load(Ordering::Relaxed) {
            return Err(Failure("cancelled"));
        }
        Ok(())
    }
    fn run(&mut self, mode: Mode, copy: bool) -> Result<()> {
        // Newly indexed files already supply their artwork in index_file.
        let rescan = mode == Mode::Rescan;
        let last_file = if rescan {
            self.db
                .query_row("SELECT coalesce(max(rowid),0) FROM files", [], |r| r.get(0))?
        } else {
            0
        };
        let mut roots = Vec::new();
        if matches!(
            mode,
            Mode::Refresh | Mode::Rescan | Mode::Startup | Mode::Network(_)
        ) {
            let only = if let Mode::Network(source) = mode {
                Some(source)
            } else {
                None
            };
            roots = self
                .db
                .prepare("SELECT id,locator,directory,managed FROM sources WHERE library=?1 AND (?2 IS NULL OR id=?2)")?
                .query_map(params![self.lib,only], |r| {
                    Ok(Root {
                        key: r.get(0)?,
                        uri: r.get(1)?,
                        folder: r.get(2)?,
                        copy: r.get(3)?,
                    })
                })?
                .collect::<rusqlite::Result<_>>()?;
        } else {
            let folder = mode == Mode::Folder;
            let operation = if self.expected.is_some() {
                "relink"
            } else if folder {
                "folder"
            } else {
                "files"
            };
            let selected = self.storage.pick(operation)?;
            if selected.is_empty() {
                self.report.cancelled = true
            }
            for uri in selected {
                let prior: Option<(String, bool)> = self
                    .db
                    .query_row(
                        "SELECT id,managed FROM sources WHERE library=? AND locator=?",
                        [self.lib, &uri],
                        |r| Ok((r.get(0)?, r.get(1)?)),
                    )
                    .optional()?;
                let (key, managed) = prior.unwrap_or_else(|| (id(), copy));
                roots.push(Root {
                    key,
                    uri,
                    folder,
                    copy: managed,
                });
            }
        }
        for root in roots {
            if let Some(path) = self.state.downloaded(&root.uri) {
                self.db.execute(
                    "UPDATE file_references SET missing=? WHERE source=?",
                    params![!path.is_file(), root.key],
                )?;
                continue;
            }
            let remote = root.uri.starts_with("network:");
            let result = if root.uri.starts_with("archive:") {
                self.check_copies(&root)
            } else if remote {
                self.check_copies(&root)
                    .and_then(|_| self.walk_network(&root, rescan))
            } else {
                self.walk(&root)
            };
            match result {
                Err(Failure("cancelled")) => {
                    self.report.cancelled = true;
                    break;
                }
                Err(Failure(code)) if remote && code != "database" => {
                    self.network_failure(code);
                }
                other => other?,
            }
        }
        if rescan && !self.report.cancelled {
            match self.reload_local_covers(last_file) {
                Err(Failure("cancelled")) => self.report.cancelled = true,
                other => other?,
            }
        }
        self.report.missing += self.db.query_row(
            "SELECT count(*) FROM files f WHERE library=? AND NOT EXISTS(
             SELECT 1 FROM file_references WHERE file=f.id AND missing=0 AND locator NOT LIKE 'network:%')",
            [self.lib],
            |r| r.get::<_, i64>(0),
        )?;
        Ok(())
    }

    // Replace the offline directory snapshot only after an entire recursive walk.
    // Books from earlier catalogs and partial scans also carry their own paths.
    fn save_folders(&mut self, root: &Root, paths: Vec<String>) -> Result<()> {
        if !self.recursive || !root.folder {
            return Ok(());
        }
        let tx = self.db.transaction()?;
        tx.execute("DELETE FROM library_folders WHERE source=?", [&root.key])?;
        {
            let mut add = tx.prepare("INSERT OR IGNORE INTO library_folders VALUES(?,?)")?;
            for path in paths {
                add.execute(params![root.key, path])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    fn network_failure(&mut self, code: &'static str) {
        self.report.network_error = Some(code);
        self.report.failed += 1;
        self.publish();
        log("warn", "import.failed");
    }

    fn walk_network(&mut self, root: &Root, rescan: bool) -> Result<()> {
        self.check()?;
        let mut provider = network::load(self.db, self.storage, self.lib, &root.key)?;
        let mut queue = vec![(provider.root(), String::new(), 0u32)];
        let mut seen = HashSet::new();
        let mut paths = Vec::new();
        let mut complete = true;
        while let Some((path, folder, depth)) = queue.pop() {
            self.check()?;
            if !seen.insert(path.clone()) {
                continue;
            }
            // Bound individual listings, not the total number of books. A
            // malformed or oversized child must not hide its siblings.
            let items = match provider.list(&path) {
                Ok(items) if items.len() <= network::PAGE_LIMIT => items,
                Ok(_) | Err(Failure("networkLimit")) => {
                    complete = false;
                    self.network_failure("networkLimit");
                    continue;
                }
                Err(Failure("networkFolder")) => {
                    complete = false;
                    self.network_failure("networkFolder");
                    continue;
                }
                Err(e) => return Err(e),
            };
            let mut sidecars = network::cache::Sidecars::new(&items);
            for chunk in items.chunks(SCAN_BATCH) {
                let mut books = Vec::new();
                for item in chunk {
                    self.check()?;
                    network::component(&item.name)?;
                    if item.directory {
                        if self.recursive {
                            if depth >= 128
                                || folder.len() + item.name.len() >= MAX_FOLDER_BYTES
                                || queue.len() >= 100_000
                            {
                                self.network_failure("networkLimit");
                                complete = false;
                                continue;
                            }
                            queue.push((
                                item.locator.clone(),
                                format!("{folder}{}/", item.name),
                                depth + 1,
                            ));
                        }
                        continue;
                    }
                    if !network::supported(&item.name) {
                        self.report.unsupported += 1;
                        self.report.visited += 1;
                    } else if item.size > network::FILE_LIMIT as i64 {
                        self.report.failed += 1;
                        self.report.visited += 1;
                        self.report.network_error = Some("fileLimit");
                    } else {
                        books.push(item);
                    }
                }
                let previews = self.index_network_batch(root, &folder, &books, rescan)?;
                self.publish();
                // Do not block SQLite writers on network requests or image decoding.
                for (item, file) in previews {
                    self.check()?;
                    let result = network::cache::reload_preview(
                        self.db,
                        &mut *provider,
                        &mut sidecars,
                        item,
                        &file,
                    );
                    self.cover_result(result)?;
                    self.publish();
                }
            }
            if !folder.is_empty() {
                paths.push(folder);
            }
        }
        self.check()?;
        // Only reconcile absent paths after a complete listing. Cached copies survive.
        if !complete {
            return Ok(());
        }
        let _guard = self.entry_guard()?;
        network::cache::reconcile(self.db, &root.key, &self.generation, self.recursive)?;
        self.save_folders(root, paths)
    }

    fn index_network_batch<'b>(
        &mut self,
        root: &Root,
        folder: &str,
        books: &[&'b Entry],
        rescan: bool,
    ) -> Result<Vec<(&'b Entry, String)>> {
        if books.is_empty() {
            return Ok(Vec::new());
        }
        let _guard = self.entry_guard()?;
        let tx = self
            .db
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        let mut previews = Vec::new();
        let mut known = 0;
        for item in books {
            if self.state.cancel.load(Ordering::Relaxed) {
                return Err(Failure("cancelled"));
            }
            if let Some(file) =
                network::cache::index(&tx, self.lib, &root.key, folder, item, &self.generation)?
            {
                known += 1;
                if rescan {
                    previews.push((*item, file));
                }
            }
        }
        tx.commit()?;
        self.report.visited += books.len();
        self.report.added += books.len() - known;
        self.report.unchanged += known;
        Ok(previews)
    }

    fn walk(&mut self, root: &Root) -> Result<()> {
        let excluded = [
            self.state.copies(),
            self.state.network_cache(),
            self.state.downloads(true),
            self.state.downloads(false),
        ];
        let mut unchanged = Vec::with_capacity(SCAN_BATCH);

        let mut queue = vec![(root.uri.clone(), String::new())];
        let mut seen = HashSet::new();
        let mut paths = Vec::new();
        let mut complete = true;
        let mut registered = false;
        while let Some((uri, folder)) = queue.pop() {
            self.check()?;
            if !seen.insert(uri.clone()) {
                continue;
            }
            let entries = match self.storage.list(&uri, root.folder) {
                Ok(entries) => entries,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
                Err(_) => {
                    self.report.denied += 1;
                    log("warn", "permission.missing");
                    complete = false;
                    continue;
                }
            };
            if !registered && self.expected.is_none() {
                self.register(root)?;
                registered = true;
            }
            let mut pending = Vec::new();
            for entry in entries {
                if self.state.cancel.load(Ordering::Relaxed) {
                    self.flush_files(root, &folder, &mut pending)?;
                    return Err(Failure("cancelled"));
                }
                // Never re-import our own temporary files or managed copies.
                if excluded
                    .iter()
                    .any(|d| std::path::Path::new(&entry.locator).starts_with(d))
                {
                    continue;
                }
                if entry.directory {
                    if self.recursive && folder.len() + entry.name.len() < MAX_FOLDER_BYTES {
                        queue.push((entry.locator, format!("{folder}{}/", entry.name)))
                    } else if self.recursive {
                        self.report.failed += 1;
                        complete = false;
                        log("warn", "scan.depth_limit");
                    }
                    continue;
                }
                self.report.visited += 1;
                if self.unchanged(root, &entry)? {
                    self.report.unchanged += 1;
                    unchanged.push(entry.locator);
                    if unchanged.len() == SCAN_BATCH {
                        self.mark_seen(root, &mut unchanged)?;
                        self.publish();
                    }
                    continue;
                }
                match self.process(root, entry, &folder, &mut pending) {
                    Ok(()) => {}
                    Err(Failure("invalid")) => {
                        self.report.invalid += 1;
                        log("warn", "metadata.invalid")
                    }
                    Err(Failure("unsupported")) => {
                        self.report.unsupported += 1;
                        log("info", "scan.unsupported")
                    }
                    Err(Failure("permission")) => {
                        self.report.denied += 1;
                        log("warn", "permission.missing");
                        complete = false
                    }
                    Err(Failure("io" | "missing")) => {
                        self.report.failed += 1;
                        complete = false;
                        log("warn", "import.failed")
                    }
                    Err(Failure("cancelled")) => {
                        self.flush_files(root, &folder, &mut pending)?;
                        return Err(Failure("cancelled"));
                    }
                    Err(e) => return Err(e),
                }
                self.publish();
            }
            self.flush_files(root, &folder, &mut pending)?;
            if !folder.is_empty() {
                paths.push(folder);
            }
        }
        self.check()?;
        self.mark_seen(root, &mut unchanged)?;
        if complete {
            self.save_folders(root, paths)?;
            // A shallow refresh cannot infer anything about descendants.
            self.db.execute("UPDATE file_references SET missing=1 WHERE source=? AND generation<>? AND (? OR folder='') AND locator NOT LIKE 'managed:%'",params![root.key,self.generation,self.recursive])?;
        }
        self.check_copies(root)
    }
    fn check_copies(&self, root: &Root) -> Result<()> {
        let _guard = self.entry_guard()?;
        if root.copy {
            let mut stmt = self.db.prepare(
                "SELECT locator FROM file_references WHERE source=? AND (locator LIKE 'managed:%' OR locator LIKE 'cache:%')",
            )?;
            for row in stmt.query_map([&root.key], |r| r.get::<_, String>(0))? {
                self.check()?;
                let locator = row?;
                let missing = if let Some(fp) = locator.strip_prefix("cache:") {
                    !self
                        .state
                        .network_cache()
                        .join(fp.split(':').next().unwrap_or_default())
                        .is_file()
                } else {
                    !self.state.copies().join(&locator[8..]).is_file()
                };
                self.db.execute(
                    "UPDATE file_references SET missing=? WHERE source=? AND locator=?",
                    params![missing, root.key, locator],
                )?;
            }
        }
        Ok(())
    }

    fn register(&self, root: &Root) -> Result<()> {
        let label = if root.folder {
            self.storage.label(&root.uri)
        } else {
            String::new()
        };
        self.db.execute(
            "INSERT INTO sources VALUES(?,?,?,?,?,?) ON CONFLICT(library,locator) DO UPDATE SET label=excluded.label",
            params![root.key, self.lib, root.uri, label, root.folder, root.copy],
        )?;
        Ok(())
    }
    fn unchanged(&self, root: &Root, e: &Entry) -> Result<bool> {
        if self.expected.is_some() || e.stamp <= 0 || e.size < 0 {
            return Ok(false);
        }
        let prior: Option<String> = self
            .db
            .prepare_cached(
                "SELECT fingerprint FROM file_references r JOIN files f ON f.id=r.file
            WHERE source=? AND locator=? AND stamp=? AND r.size=? AND missing=0",
            )?
            .query_row(params![root.key, e.locator, e.stamp, e.size], |r| r.get(0))
            .optional()?;
        Ok(prior.is_some_and(|fp| !root.copy || self.state.copies().join(fp).is_file()))
    }

    // Only the final reconciliation interprets a missing generation. A cancelled
    // walk never reconciles, so it can drop a partially filled buffer safely.
    fn mark_seen(&mut self, root: &Root, locators: &mut Vec<String>) -> Result<()> {
        if locators.is_empty() {
            return Ok(());
        }
        let _guard = self.entry_guard()?;
        let tx = self
            .db
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        {
            let mut update = tx.prepare_cached(
                "UPDATE file_references SET generation=? WHERE source=? AND locator=?",
            )?;
            for path in locators.iter() {
                update.execute(params![self.generation, root.key, path])?;
            }
        }
        tx.commit()?;
        locators.clear();
        Ok(())
    }

    fn process(
        &mut self,
        root: &Root,
        e: Entry,
        folder: &str,
        pending: &mut Vec<PendingFile>,
    ) -> Result<()> {
        let mut file = self.storage.open(&e.locator)?;
        let mut temp = if root.copy || file.stream_position().is_err() {
            let dir = self.state.copies();
            std::fs::create_dir_all(&dir)?;
            Some(NamedTempFile::new_in(&dir)?)
        } else {
            None
        };
        let mut hash = Sha256::new();
        let mut size = 0i64;
        let mut buf = vec![0; 65536];
        loop {
            self.check()?;
            let n = file.read(&mut buf)?;
            if n == 0 {
                break;
            }
            size += n as i64;
            hash.update(&buf[..n]);
            if let Some(t) = temp.as_mut() {
                t.write_all(&buf[..n])?;
            }
        }
        if e.size >= 0 && e.size != size {
            return Err(Failure("io"));
        }
        let fp = fingerprint(hash);
        if self.expected.as_ref().is_some_and(|s| s != &fp) {
            return Err(Failure("mismatch"));
        }
        let _guard = self.entry_guard()?;
        // Preserve first-file identity and format detection for copies in
        // the same batch, including identical bytes with another extension.
        if pending.iter().any(|item| item.fp == fp) {
            self.flush_files(root, folder, pending)?;
        }
        let existing: Option<String> = self
            .db
            .prepare_cached("SELECT id FROM files WHERE library=? AND fingerprint=?")?
            .query_row([self.lib, &fp], |r| r.get(0))
            .optional()?;
        let publication = if existing.is_none() {
            let data = temp.as_mut().map_or(&mut file, NamedTempFile::as_file_mut);
            data.rewind()?;
            let publication = Embedded.inspect(data, &e.name).map_err(Failure)?;
            log("info", "metadata.read");
            Some(publication)
        } else {
            None
        };
        self.check()?;
        if root.copy
            && let Some(tmp) = temp
        {
            let dest = self.state.copies().join(&fp);
            if !dest.exists() {
                tmp.as_file().sync_all()?;
                tmp.persist_noclobber(dest).map_err(|e| e.error)?;
            }
        }
        if self.expected.is_some() {
            self.register(root)?;
        }
        let has_cover = publication.as_ref().is_some_and(|p| p.cover.is_some());
        if has_cover {
            self.flush_files(root, folder, pending)?;
        }
        pending.push(PendingFile {
            entry: e,
            fp,
            size,
            publication,
            existing,
        });
        // Only batch lightweight references. Cover bytes, managed files,
        // relinks and interruptible startup work stay single-entry operations.
        if pending.len() >= LOCAL_BATCH
            || has_cover
            || root.copy
            || self.expected.is_some()
            || self.report.startup
        {
            self.flush_files(root, folder, pending)?;
        }
        Ok(())
    }

    fn flush_files(
        &mut self,
        root: &Root,
        folder: &str,
        pending: &mut Vec<PendingFile>,
    ) -> Result<()> {
        if pending.is_empty() {
            return Ok(());
        }
        let mut report = self.report.clone();
        let tx = self
            .db
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        for PendingFile {
            entry: e,
            fp,
            size,
            publication,
            existing,
        } in pending.drain(..)
        {
            let key = index_file(&tx, self.lib, &fp, size, publication, existing, &mut report)?;
            let reference = |uri: &str| {
                tx.prepare_cached(
                    "INSERT OR REPLACE INTO file_references VALUES(?,?,?,?,?,?,?,0,?)",
                )?
                .execute(params![
                    root.key,
                    uri,
                    key,
                    folder,
                    e.name,
                    e.stamp,
                    size,
                    self.generation
                ])
            };
            reference(&e.locator)?;
            if root.copy {
                reference(&format!("managed:{fp}"))?;
            }
        }
        tx.commit()?;
        self.report = report;
        Ok(())
    }
}
pub(crate) fn fingerprint(hash: Sha256) -> String {
    hash.finalize()
        .iter()
        .fold(String::with_capacity(64), |mut out, b| {
            use std::fmt::Write;
            write!(out, "{b:02x}").unwrap();
            out
        })
}

pub(crate) fn identity(data: &Metadata) -> (String, String) {
    let norm = |s: &str| {
        s.split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .to_lowercase()
    };
    let identifier = norm(&data.identifier).replace(['-', ' '], "");
    let title = norm(&data.title);
    let author = norm(&data.author);
    let work = if author.is_empty() {
        String::new()
    } else {
        json!([title, author]).to_string()
    };
    let group = if !identifier.is_empty() {
        format!("id:{}", identifier.trim_start_matches("urn:isbn:"))
    } else {
        format!("work:{}", json!([title, author]))
    };
    (group, work)
}

fn index_file(
    tx: &Connection,
    lib: &str,
    fp: &str,
    size: i64,
    publication: Option<crate::formats::Publication>,
    existing: Option<String>,
    report: &mut Progress,
) -> Result<String> {
    let key = if let Some(publication) = publication {
        let data = &publication.data;
        let (group, work) = identity(data);
        // Prefer a shared identifier. Different editions may have distinct ISBNs.
        // Separate equality probes let SQLite use both composite indexes,
        // even for the common case of an empty author/work key.
        let book: Option<String> = tx
            .prepare_cached(
                "SELECT e.book FROM (
                   SELECT rowid AS rid,edition,0 AS priority FROM files
                     WHERE library=?1 AND grouping_key=?2
                   UNION ALL
                   SELECT rowid,edition,1 FROM files
                     WHERE ?3<>'' AND library=?1 AND work_key=?3
                 ) f JOIN editions e ON e.id=f.edition
                 WHERE NOT EXISTS(SELECT 1 FROM editions other JOIN files x ON x.edition=other.id
                                WHERE other.book=e.book AND x.format=?4)
                 ORDER BY f.priority, f.rid LIMIT 1",
            )?
            .query_row(params![lib, group, work, publication.format], |r| r.get(0))
            .optional()?;
        let new = book.is_none();
        let book = book.unwrap_or_else(id);
        if new {
            tx.prepare_cached("INSERT INTO books(id,library) VALUES(?,?)")?
                .execute([&book, lib])?;
        }
        let edition = id();
        let key = id();
        tx.prepare_cached("INSERT INTO editions VALUES(?,?,?)")?
            .execute(params![edition, book, data.identifier])?;
        tx.prepare_cached("INSERT INTO files VALUES(?,?,?,?,?,?,?,?,?)")?
            .execute(params![
                key,
                lib,
                edition,
                fp,
                publication.format,
                size,
                group,
                work,
                json!(data).to_string()
            ])?;
        if new {
            tx.prepare_cached("UPDATE books SET preferred=? WHERE id=?")?
                .execute([&key, &book])?;
            catalog::index_metadata(tx, &book, data)?;
        }
        if let Some(bytes) = publication.cover {
            match catalog::artwork(tx, &book, &bytes, false) {
                Err(Failure("image")) => {
                    report.artwork += 1;
                    log("warn", "cover.failed")
                }
                result => result?,
            }
        }
        report.added += 1;
        key
    } else {
        report.duplicates += 1;
        log("info", "scan.duplicate");
        existing.unwrap()
    };

    Ok(key)
}

pub fn downloaded(
    state: &Catalog,
    db: &mut Connection,
    lib: &str,
    mut temp: NamedTempFile,
    (format, title): (&str, &str),
    fp: &str,
    cancelled: &std::sync::atomic::AtomicBool,
) -> Result<String> {
    let _guard = state.exclusive()?;
    let size = temp.as_file().metadata()?.len();
    let name = format!(
        "{}.{}",
        title
            .chars()
            .filter(|c| c.is_alphanumeric() || *c == ' ')
            .take(120)
            .collect::<String>()
            .trim(),
        format.to_lowercase()
    );
    let publication = Embedded
        .inspect(temp.as_file_mut(), &name)
        .map_err(Failure)?;
    if publication.format != format {
        return Err(Failure("invalid"));
    }
    temp.rewind()?;
    crate::reader::validate_download(temp.reopen()?, format, size).map_err(Failure)?;
    if cancelled.load(Ordering::Acquire) {
        return Err(Failure("cancelled"));
    }
    let tx = db.transaction()?;
    let local: bool = tx.query_row(
        "SELECT location='local' FROM storage_policy,libraries WHERE libraries.id=?",
        [lib],
        |r| r.get(0),
    )?;
    let prefix = if local { "local-download" } else { "download" };
    let uri = format!("{prefix}:{fp}");
    let dest = state.downloaded(&uri).ok_or(Failure("invalid"))?;
    let existing: Option<String> = tx
        .query_row(
            "SELECT id FROM files WHERE library=? AND fingerprint=?",
            params![lib, fp],
            |r| r.get(0),
        )
        .optional()?;
    let publication = existing.is_none().then_some(publication);
    let key = index_file(
        &tx,
        lib,
        fp,
        size as i64,
        publication,
        existing,
        &mut Progress::default(),
    )?;
    tx.execute(
        "INSERT OR IGNORE INTO sources VALUES(?,?,?,'',0,1)",
        params![id(), lib, uri],
    )?;
    tx.execute("INSERT OR REPLACE INTO file_references SELECT id,locator,?,'',?,0,?,0,? FROM sources WHERE library=? AND locator=?",params![key,name,size as i64,id(),lib,uri])?;
    let book: String = tx.query_row(
        "SELECT book FROM editions e JOIN files f ON f.edition=e.id WHERE f.id=?",
        [key],
        |r| r.get(0),
    )?;
    if !dest.exists() {
        temp.as_file().sync_all()?;
        if cancelled.load(Ordering::Acquire) {
            return Err(Failure("cancelled"));
        }
        temp.persist_noclobber(dest).map_err(|e| e.error)?;
    } else {
        let mut source = std::fs::File::open(dest)?;
        let mut digest = Sha256::new();
        let mut buf = [0; 65536];
        loop {
            if cancelled.load(Ordering::Acquire) {
                return Err(Failure("cancelled"));
            }
            let n = source.read(&mut buf)?;
            if n == 0 {
                break;
            }
            digest.update(&buf[..n]);
        }
        if digest
            .finalize()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>()
            != fp
        {
            return Err(Failure("invalid"));
        }
    }
    tx.commit()?;
    Ok(book)
}
