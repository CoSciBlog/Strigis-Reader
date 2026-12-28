//! Device-local, read-only directory sources. Credentials and remote locators
//! never enter the reader, sync protocol, diagnostic events or backup records.
pub(crate) mod cache;
pub(crate) mod cloud;
pub(crate) mod connections;
pub(crate) mod policy;
use connections::{Input, Reference};
mod dav;
mod ftp;
mod preview;
mod smb;
mod subfolders;
pub use subfolders::FolderBatch;
#[cfg(test)]
mod tests;
#[cfg(test)]
pub(crate) use tests::exercise_dav;

use crate::{
    catalog::{Failure, Result, id},
    storage::{Entry, Storage},
};
use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    io::{Read, Write},
    time::{Duration, Instant},
};
use url::Url;

pub const PAGE_LIMIT: usize = 50_000;
pub(crate) const FILE_LIMIT: u64 = 256 * 1024 * 1024;
const LIST_BYTES: u64 = 32 * 1024 * 1024;
const BAD: Failure = Failure("networkConfig");
const LIST: Failure = Failure("networkFolder");
const IO: Failure = Failure("networkIo");
const AUTH: Failure = Failure("networkAuth");
const LIMIT: Failure = Failure("networkLimit");

#[derive(Deserialize, Serialize, Clone, Copy, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Nextcloud,
    Webdav,
    Ftp,
    Smb,
    Onedrive,
    Googledrive,
    Dropbox,
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Config {
    pub provider: Kind,
    pub server: String,
    pub path: String,
    pub user: String,
    pub password: String,
    pub allow_plain_ftp: bool,
}

#[derive(Deserialize, Serialize)]
struct Record {
    library: String,
    source: String,
    config: Input,
}

pub trait Folder {
    fn root(&self) -> String;
    fn directory(&self, _folder: &str) -> Result<Option<String>> {
        Ok(None)
    }
    fn list(&mut self, location: &str) -> Result<Vec<Entry>>;
    fn fetch(&mut self, location: &str, transfer: &mut Transfer<'_>) -> Result<()>;
    fn range(&mut self, item: &Entry, offset: u64, buf: &mut [u8]) -> Result<()>;
    fn server_preview(&self, _item: &Entry) -> Result<Option<Vec<u8>>> {
        Ok(None)
    }
}

pub struct Transfer<'a> {
    out: &'a mut dyn Write,
    cancel: &'a dyn Fn() -> bool,
    remaining: &'a mut u64,
    limit: u64,
    digest: Sha256,
    monitor: Option<&'a mut dyn FnMut(u64) -> Result<()>>,
}
impl<'a> Transfer<'a> {
    pub fn new(
        out: &'a mut dyn Write,
        cancel: &'a dyn Fn() -> bool,
        remaining: &'a mut u64,
        size: i64,
    ) -> Result<Self> {
        if size > FILE_LIMIT as i64 {
            return Err(Failure("fileLimit"));
        }
        if size >= 0 && size as u64 > *remaining {
            return Err(LIMIT);
        }
        Ok(Self {
            out,
            cancel,
            remaining,
            digest: Sha256::new(),
            monitor: None,
            limit: if size < 0 { FILE_LIMIT } else { size as u64 },
        })
    }
    fn receive(&mut self, mut reader: impl Read) -> Result<()> {
        let start = Instant::now();
        let mut buffer = vec![0; 65536];
        loop {
            if (self.cancel)() {
                return Err(Failure("cancelled"));
            }
            if start.elapsed() > Duration::from_secs(300) {
                return Err(IO);
            }
            let n = reader.read(&mut buffer).map_err(|_| IO)?;
            if n == 0 {
                return Ok(());
            }
            self.limit = self
                .limit
                .checked_sub(n as u64)
                .ok_or(Failure("fileLimit"))?;
            *self.remaining = self.remaining.checked_sub(n as u64).ok_or(LIMIT)?;
            if let Some(check) = &mut self.monitor {
                check(n as u64)?;
            }
            self.out.write_all(&buffer[..n])?;
            self.digest.update(&buffer[..n]);
        }
    }
}

fn listing(reader: impl Read) -> Result<String> {
    let mut bytes = Vec::new();
    reader
        .take(LIST_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| IO)?;
    if bytes.len() as u64 > LIST_BYTES {
        return Err(LIMIT);
    }
    String::from_utf8(bytes).map_err(|_| LIST)
}

pub fn supported(name: &str) -> bool {
    name.rsplit_once('.').is_some_and(|(_, ext)| {
        matches!(
            ext.to_ascii_lowercase().as_str(),
            "epub" | "pdf" | "cbz" | "mobi" | "azw3" | "fb2" | "txt"
        )
    })
}

pub fn component(name: &str) -> Result<()> {
    if name.is_empty()
        || name.len() > 512
        || matches!(name, "." | "..")
        || name.contains(['/', '\\'])
        || name.chars().any(char::is_control)
    {
        return Err(LIST);
    }
    Ok(())
}

fn stamp(revision: &str) -> i64 {
    if revision.is_empty() {
        return 0;
    }
    i64::from_be_bytes(Sha256::digest(revision)[..8].try_into().unwrap()) & i64::MAX
}

impl Config {
    fn validate(&self) -> Result<()> {
        if self.server.trim().is_empty()
            || self.server.len() > 4096
            || self.path.len() > 2048
            || self.server.chars().any(char::is_control)
            || self.user.len() > 512
            || self.password.len() > if self.provider.drive() { 32768 } else { 4096 }
            || self.user.contains(':')
            || self
                .user
                .chars()
                .chain(self.password.chars())
                .any(char::is_control)
            || self
                .path
                .trim_matches('/')
                .split('/')
                .filter(|_| !self.path.trim_matches('/').is_empty())
                .any(|s| component(s).is_err())
            || (self.provider == Kind::Ftp && !self.allow_plain_ftp)
            || (self.provider == Kind::Smb && (!self.user.is_empty() || !self.password.is_empty()))
            || (self.provider == Kind::Nextcloud
                && (component(&self.user).is_err() || self.password.is_empty()))
            || (self.user.is_empty() && !self.password.is_empty())
        {
            return Err(BAD);
        }
        Ok(())
    }
    fn url(&self, scheme: &str) -> Result<Url> {
        let raw = self.server.trim();
        if raw.contains(['@', '\\', '?', '#']) || raw.len() > 1024 {
            return Err(BAD);
        }
        if scheme == "https" {
            let (prefix, rest) = raw.split_once("://").ok_or(BAD)?;
            if prefix.eq_ignore_ascii_case("http") {
                return Err(Failure("networkHttps"));
            }
            // Avoid URL parser recovery that treats a path as a missing authority.
            if !prefix.eq_ignore_ascii_case(scheme) || rest.starts_with('/') {
                return Err(BAD);
            }
        }
        let url = Url::parse(raw).map_err(|_| BAD)?;
        if url.scheme() != scheme
            || !url.has_host()
            || !url.username().is_empty()
            || url.password().is_some()
            || url.port() == Some(0)
        {
            return Err(BAD);
        }
        Ok(url)
    }
    fn open<'a>(&self, storage: &'a dyn Storage) -> Result<Box<dyn Folder + 'a>> {
        self.validate()?;
        Ok(match self.provider {
            Kind::Nextcloud | Kind::Webdav => Box::new(dav::Dav::new(self)?),
            Kind::Ftp => Box::new(ftp::Ftp::new(self)?),
            Kind::Smb => Box::new(smb::Share::new(storage, self)?),
            Kind::Onedrive | Kind::Googledrive | Kind::Dropbox => cloud::open(storage, self)?,
        })
    }
}

pub(crate) fn create_dav_folder(config: &Config, name: &str) -> Result<()> {
    if config.user.is_empty() || config.password.is_empty() {
        return Err(AUTH);
    }
    let path = config.path.trim_matches('/');
    if path.contains(['?', '#']) || path.len() + usize::from(!path.is_empty()) + name.len() > 512 {
        return Err(Failure("folderName"));
    }
    dav::Dav::new(config)?.create_folder(name)
}

pub fn browse(storage: &dyn Storage, config: &Config) -> Result<Value> {
    #[cfg(target_os = "android")]
    if config.provider == Kind::Smb {
        return Err(BAD);
    }
    list_folder(storage, config)
}

pub fn browse_input(db: &Connection, storage: &dyn Storage, input: &Input) -> Result<Value> {
    match input {
        Input::Direct(config) => browse(storage, config),
        Input::Saved(reference) => {
            list_folder(storage, &connections::resolve(db, storage, reference)?)
        }
    }
}

fn list_folder(storage: &dyn Storage, config: &Config) -> Result<Value> {
    let (folders, count) = folder_contents(storage, config)?;
    Ok(json!({"folders":folders,"books":count}))
}

fn folder_contents(storage: &dyn Storage, config: &Config) -> Result<(Vec<String>, usize)> {
    let mut client = config.open(storage)?;
    let items = client.list(&client.root())?;
    if items.len() > PAGE_LIMIT {
        return Err(LIMIT);
    }
    let mut folders = Vec::new();
    let mut count = 0;
    for item in items {
        component(&item.name)?;
        if item.directory {
            folders.push(item.name)
        } else if supported(&item.name) {
            count += 1
        }
    }
    folders.sort_unstable();
    Ok((folders, count))
}

pub struct ConnectionDraft {
    name: String,
    config: Config,
    reference: Option<Reference>,
}

fn pick_system(_storage: &dyn Storage, config: Config) -> Result<Config> {
    #[cfg(target_os = "android")]
    let config = if config.provider == Kind::Smb {
        let server = _storage
            .pick("folder")?
            .into_iter()
            .next()
            .ok_or(Failure("cancelled"))?;
        Config {
            server,
            path: String::new(),
            ..config
        }
    } else {
        config
    };
    Ok(config)
}

fn check_root(storage: &dyn Storage, config: &mut Config) -> Result<()> {
    let mut client = config.open(storage)?;
    let root = client.root();
    if client.list(&root)?.len() > PAGE_LIMIT {
        return Err(LIMIT);
    }
    if config.provider.drive() && !config.path.trim_matches('/').is_empty() {
        cloud::anchor(storage, config, root)?;
    }
    Ok(())
}

// Finish system pickers and network calls before starting a catalog write transaction.
pub fn prepare(
    db: &Connection,
    storage: &dyn Storage,
    name: &str,
    input: Input,
) -> Result<ConnectionDraft> {
    let name = name.trim();
    if component(name).is_err() || name.len() > 160 {
        return Err(Failure("name"));
    }
    let input = input.pick(storage)?;
    let (mut config, reference) = input.resolve(db, storage)?;
    check_root(storage, &mut config)?;
    Ok(ConnectionDraft {
        name: name.into(),
        config,
        reference,
    })
}

pub fn connect(
    tx: &rusqlite::Transaction<'_>,
    storage: &dyn Storage,
    library: &str,
    draft: ConnectionDraft,
) -> Result<String> {
    let ConnectionDraft {
        name,
        config,
        reference,
    } = draft;
    let source = id();
    let key = serde_json::to_vec(&(
        config.provider,
        config.server.trim_end_matches('/'),
        config.path.trim_matches('/'),
        &config.user,
    ))
    .map_err(|_| BAD)?;
    use base64::prelude::*;
    let locator = format!(
        "network:{}",
        BASE64_URL_SAFE_NO_PAD.encode(Sha256::digest(key))
    );
    let provider = json!(config.provider);
    let record = Record {
        library: library.into(),
        source: source.clone(),
        config: match reference {
            Some(link) => Input::Saved(link),
            None => Input::Direct(config),
        },
    };
    let sealed = storage.vault(true, &serde_json::to_string(&record).map_err(|_| BAD)?)?;
    if tx.execute(
        "INSERT OR IGNORE INTO sources VALUES(?,?,?,?,1,1)",
        params![source, library, locator, format!("{name}/")],
    )? == 0
    {
        return Err(Failure("networkDuplicate"));
    }
    tx.execute(
        "INSERT INTO network_folders VALUES(?,?,?)",
        params![source, provider.as_str(), sealed],
    )?;
    if let Input::Saved(link) = record.config {
        tx.execute(
            "INSERT INTO network_links(source,connection) VALUES(?,?)",
            params![source, link.connection],
        )?;
    }
    Ok(source)
}

pub fn load<'a>(
    db: &Connection,
    storage: &'a dyn Storage,
    library: &str,
    source: &str,
) -> Result<Box<dyn Folder + 'a>> {
    let sealed: String = db.query_row(
        "SELECT sealed FROM network_folders WHERE source=?",
        [source],
        |r| r.get(0),
    )?;
    let record: Record =
        serde_json::from_str(&storage.vault(false, &sealed)?).map_err(|_| Failure("vault"))?;
    if record.library != library || record.source != source {
        return Err(Failure("vault"));
    }
    match record.config {
        Input::Direct(config) => config.open(storage),
        Input::Saved(link) => connections::resolve(db, storage, &link)?.open(storage),
    }
}

pub fn disconnect(db: &mut Connection, library: &str, source: &str) -> Result<()> {
    let tx = db.transaction()?;
    if tx.execute("UPDATE sources SET locator='archive:'||id WHERE library=? AND id=? AND id IN (SELECT source FROM network_folders)",params![library,source])?!=1{return Err(BAD)}
    tx.execute("DELETE FROM network_folders WHERE source=?", [source])?;
    tx.execute("DELETE FROM library_folders WHERE source=?", [source])?;
    cache::forget(&tx, source)?;
    tx.execute("DELETE FROM sources WHERE id=? AND NOT EXISTS(SELECT 1 FROM file_references WHERE source=sources.id)",[source])?;
    tx.commit()?;
    Ok(())
}
