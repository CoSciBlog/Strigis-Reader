use super::*;

// Windows owns the SMB session. Android owns the granted document tree.
// Never accept content URIs or native paths from the webview.
pub(super) struct Share<'a> {
    storage: &'a dyn Storage,
    root: String,
    cloud: bool,
}
impl<'a> Share<'a> {
    pub(super) fn cloud(storage: &'a dyn Storage, root: String) -> Self {
        Self {
            storage,
            root,
            cloud: true,
        }
    }
    fn error(&self) -> Failure {
        if self.cloud {
            Failure("driveFolder")
        } else {
            Failure("networkSmb")
        }
    }
    pub(super) fn new(storage: &'a dyn Storage, config: &Config) -> Result<Self> {
        #[cfg(windows)]
        let root = unc(&config.server, &config.path)?;
        #[cfg(target_os = "android")]
        let root = {
            if !config.server.starts_with("content://") {
                return Err(BAD);
            }
            // Resolve child names only within the document tree granted by the picker.
            let mut root = config.server.clone();
            for part in config.path.split('/').filter(|s| !s.is_empty()) {
                component(part)?;
                let entries = storage
                    .list(&root, true)
                    .map_err(|_| Failure("networkSmb"))?;
                if entries.len() > PAGE_LIMIT {
                    return Err(LIMIT);
                }
                root = entries
                    .into_iter()
                    .find(|e| e.directory && e.name == part)
                    .ok_or(LIST)?
                    .locator;
            }
            root
        };
        Ok(Self {
            storage,
            root,
            cloud: false,
        })
    }
}

#[cfg(windows)]
fn unc(server: &str, path: &str) -> Result<String> {
    let normalized = server.trim().replace('\\', "/");
    let address = normalized
        .strip_prefix("smb://")
        .or_else(|| normalized.strip_prefix("//"))
        .ok_or(BAD)?;
    let (host, share) = address.trim_end_matches('/').split_once('/').ok_or(BAD)?;
    if host.is_empty()
        || host.len() > 253
        || host.starts_with('.')
        || host.ends_with('.')
        || !host
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'.' | b'-' | b'_'))
    {
        return Err(BAD);
    }
    let mut root = format!(r"\\{host}");
    for part in share
        .split('/')
        .chain(path.split('/').filter(|s| !s.is_empty()))
    {
        component(part)?;
        if part.contains([':', '?', '*', '"', '<', '>', '|']) || part.ends_with(['.', ' ']) {
            return Err(BAD);
        }
        root.push('\\');
        root.push_str(part);
    }
    Ok(root)
}

impl Folder for Share<'_> {
    fn root(&self) -> String {
        self.root.clone()
    }
    fn list(&mut self, location: &str) -> Result<Vec<Entry>> {
        let items = if self.cloud {
            self.storage.cloud_list(location)
        } else {
            self.storage.list(location, true)
        }
        .map_err(|_| self.error())?;
        if items.len() > PAGE_LIMIT {
            return Err(LIMIT);
        }
        Ok(items)
    }
    fn range(&mut self, item: &Entry, offset: u64, buf: &mut [u8]) -> Result<()> {
        use std::io::{Seek, SeekFrom};
        let mut file = self.storage.open(&item.locator).map_err(|_| self.error())?;
        file.seek(SeekFrom::Start(offset))?;
        file.read_exact(buf)?;
        Ok(())
    }
    fn fetch(&mut self, location: &str, transfer: &mut Transfer<'_>) -> Result<()> {
        transfer.receive(self.storage.open(location).map_err(|_| self.error())?)
    }
}
