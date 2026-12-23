//! Explicit offline copies. Only catalog IDs cross the webview boundary.
use super::{Catalog, Connection, Entry, Failure, Remote, Result, Storage, load};
use crate::network::Folder;
use std::collections::HashMap;

#[derive(serde::Deserialize)]
pub struct Selection {
    pub book: String,
    pub file: String,
}

// Reuse the connection and at most one directory listing for adjacent books.
// Retain duplicate names as ambiguous instead of trusting an arbitrary match.
pub struct Batch<'a> {
    provider: Box<dyn Folder + 'a>,
    source: String,
    folder: Option<String>,
    entries: HashMap<String, Option<Entry>>,
}

impl<'a> Batch<'a> {
    pub fn cache(
        batch: &mut Option<Self>,
        catalog: &Catalog,
        storage: &'a dyn Storage,
        db: &mut Connection,
        library: &str,
        target: &Selection,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<bool> {
        if cancelled() {
            return Err(Failure("cancelled"));
        }
        let remote = Remote::lookup(db, &target.book, &target.file)?
            .filter(|remote| remote.library == library)
            .ok_or(Failure("access"))?;
        // A queued request may have been satisfied by the reader in the meantime.
        if db.query_row(
            "SELECT EXISTS(SELECT 1 FROM file_references WHERE file=? AND missing=0
             AND locator NOT LIKE 'remote:%' AND locator NOT LIKE 'network:%')",
            [&target.file],
            |r| r.get::<_, bool>(0),
        )? {
            return Ok(false);
        }
        if batch.as_ref().is_none_or(|b| b.source != remote.source) {
            *batch = Some(Self {
                provider: load(db, storage, library, &remote.source)?,
                source: remote.source.clone(),
                folder: None,
                entries: HashMap::new(),
            });
        }
        let current = batch.as_mut().ok_or(Failure("access"))?;
        if current.folder.as_ref() != Some(&remote.folder) {
            current.entries.clear();
            current.folder = None;
            for entry in remote.listing(&mut *current.provider, cancelled)? {
                if !entry.directory {
                    current
                        .entries
                        .entry(entry.name.clone())
                        .and_modify(|v| *v = None)
                        .or_insert(Some(entry));
                }
            }
            current.folder = Some(remote.folder.clone());
        }
        let item = current
            .entries
            .get(&remote.name)
            .ok_or(Failure("changed"))?
            .as_ref()
            .ok_or(Failure("networkFolder"))?;
        remote.check_entry(item)?;
        remote.download(
            catalog,
            storage,
            db,
            &mut *current.provider,
            item,
            cancelled,
        )?;
        Ok(true)
    }
}
