//! A preview authorizes only the immediate children returned by the provider.
use super::*;
use std::collections::{BTreeMap, BTreeSet};

pub(super) struct Preview {
    pub ticket: String,
    parent: String,
    source: Source,
}

enum Source {
    Local {
        ticket: String,
        children: BTreeMap<String, String>,
    },
    Network {
        batch: network::FolderBatch,
        children: BTreeSet<String>,
    },
}

impl Catalog {
    pub(super) fn preview_libraries(
        &self,
        db: &Connection,
        storage: &dyn Storage,
        source: InitialSource,
    ) -> Result<Value> {
        let (parent, source) = match source {
            InitialSource::Opds { .. } => return Err(Failure("invalid")),
            InitialSource::Folder { ticket } => {
                let pending = self.pending_folder.lock().unwrap();
                let folder = pending
                    .as_ref()
                    .filter(|f| f.ticket == ticket)
                    .ok_or(Failure("cancelled"))?;
                let mut children = BTreeMap::new();
                for entry in storage
                    .list(&folder.uri, true)?
                    .into_iter()
                    .filter(|e| e.directory)
                {
                    if children.insert(entry.name, entry.locator).is_some() {
                        return Err(Failure("name"));
                    }
                }
                (
                    folder.label.trim_end_matches('/').to_owned(),
                    Source::Local { ticket, children },
                )
            }
            InitialSource::Network { config, .. } => {
                let (batch, parent, names) = network::FolderBatch::preview(db, storage, *config)?;
                (
                    parent,
                    Source::Network {
                        batch,
                        children: names.into_iter().collect(),
                    },
                )
            }
        };
        let folders: Vec<_> = match &source {
            Source::Local { children, .. } => children.keys().collect(),
            Source::Network { children, .. } => children.iter().collect(),
        };
        let ticket = id();
        let result = json!({"ticket":ticket, "parent":parent, "folders":folders});
        *self.preview.lock().unwrap() = Some(Preview {
            ticket,
            parent,
            source,
        });
        Ok(result)
    }

    pub(super) fn create_libraries(
        &self,
        db: &mut Connection,
        storage: &dyn Storage,
        ticket: &str,
        folders: Vec<String>,
        prefix: bool,
    ) -> Result<Value> {
        let mut pending = self.preview.lock().unwrap();
        let preview = pending
            .as_ref()
            .filter(|p| p.ticket == ticket)
            .ok_or(Failure("cancelled"))?;
        if folders.is_empty() || (prefix && preview.parent.is_empty()) {
            return Err(Failure("name"));
        }
        let mut local = self.pending_folder.lock().unwrap();
        let network = match &preview.source {
            Source::Local { ticket, .. } => {
                if !local.as_ref().is_some_and(|f| &f.ticket == ticket) {
                    return Err(Failure("cancelled"));
                }
                None
            }
            Source::Network { batch, .. } => Some(batch.open(db, storage)?),
        };
        // Name conflicts or vault errors roll back every row and leave the preview usable.
        let tx = db.transaction()?;
        let mut libraries = Vec::new();
        for folder in folders {
            let name = if prefix {
                format!("{} - {folder}", preview.parent)
            } else {
                folder.clone()
            };
            let library = insert_name(&tx, None, &name)?;
            match (&preview.source, &network) {
                (Source::Local { children, .. }, None) => {
                    let uri = children.get(&folder).ok_or(Failure("cancelled"))?;
                    tx.execute(
                        "INSERT INTO sources VALUES(?,?,?,?,1,0)",
                        params![id(), library, uri, format!("{folder}/")],
                    )?;
                }
                (Source::Network { children, .. }, Some(draft)) if children.contains(&folder) => {
                    network::connect(&tx, storage, &library, draft.child(&folder)?)?;
                }
                _ => return Err(Failure("cancelled")),
            }
            libraries.push(library);
        }
        tx.commit()?;
        if network.is_none() {
            *local = None;
        }
        *pending = None;
        log("info", "libraries.created");
        Ok(json!(libraries))
    }
}
