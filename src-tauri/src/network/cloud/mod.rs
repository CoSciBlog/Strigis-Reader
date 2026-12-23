//! Read-only provider connections. Only a sealed, provider-bound grant can
//! select a local tree or authorize requests to a fixed API endpoint.
use super::*;
use base64::prelude::*;
mod api;
mod login;
pub(crate) use login::Login;

impl Kind {
    pub(super) fn drive(self) -> bool {
        matches!(self, Self::Onedrive | Self::Googledrive | Self::Dropbox)
    }
}

#[derive(Serialize, Deserialize)]
struct Grant {
    anchor: Option<(String, String)>,
    provider: Kind,
    access: Access,
}

#[derive(Serialize, Deserialize)]
enum Access {
    Tree(String),
    Account {
        client: String,
        secret: String,
        refresh: String,
        account: String,
    },
}

impl Grant {
    fn identity(&self) -> String {
        let identity = match &self.access {
            Access::Tree(path) => path,
            Access::Account { account, .. } => account,
        };
        BASE64_URL_SAFE_NO_PAD.encode(Sha256::digest(identity.as_bytes()))
    }

    fn seal(&self, storage: &dyn Storage) -> Result<Value> {
        let password = storage.vault(true, &serde_json::to_string(self).map_err(|_| BAD)?)?;
        Ok(json!(Config {
            provider: self.provider,
            server: "drive-v1".into(),
            path: String::new(),
            user: self.identity(),
            password,
            allow_plain_ftp: false
        }))
    }
}

pub(crate) fn pick(storage: &dyn Storage, provider: Kind) -> Result<Value> {
    if !provider.drive() {
        return Err(BAD);
    }
    let Some(path) = storage.pick("folder")?.into_iter().next() else {
        return Ok(Value::Null);
    };
    Grant {
        anchor: None,
        provider,
        access: Access::Tree(path),
    }
    .seal(storage)
}

fn unseal(storage: &dyn Storage, config: &Config) -> Result<Grant> {
    if config.server != "drive-v1" || config.password.is_empty() || config.allow_plain_ftp {
        return Err(BAD);
    }
    let grant: Grant =
        serde_json::from_str(&storage.vault(false, &config.password)?).map_err(|_| BAD)?;
    if grant.provider != config.provider || grant.identity() != config.user {
        return Err(BAD);
    }
    Ok(grant)
}

// Anchor saved API folders by ID. A later rename cannot silently switch a
// saved connection to a different directory with the old display name.
pub(super) fn anchor(storage: &dyn Storage, config: &mut Config, root: String) -> Result<()> {
    let mut grant = unseal(storage, config)?;
    if matches!(grant.access, Access::Account { .. }) {
        grant.anchor = Some((config.path.trim_matches('/').to_owned(), root));
        config.password = storage.vault(true, &serde_json::to_string(&grant).map_err(|_| BAD)?)?;
    }
    Ok(())
}

pub(super) fn open<'a>(storage: &'a dyn Storage, config: &Config) -> Result<Box<dyn Folder + 'a>> {
    let mut grant = unseal(storage, config)?;
    let anchor = grant.anchor.take();
    let mut provider: Box<dyn Folder> = match &grant.access {
        Access::Tree(root) => Box::new(super::smb::Share::cloud(storage, root.clone())),
        Access::Account { .. } => Box::new(api::Drive::new(grant)?),
    };
    let mut root = provider.root();
    let mut path = config.path.trim_matches('/');
    if let Some((base, locator)) = anchor {
        path = path
            .strip_prefix(&base)
            .filter(|tail| base.is_empty() || tail.is_empty() || tail.starts_with('/'))
            .ok_or(BAD)?;
        root = locator;
    }
    for part in path.split('/').filter(|p| !p.is_empty()) {
        component(part)?;
        let mut dirs = provider
            .list(&root)?
            .into_iter()
            .filter(|e| e.directory && e.name == part);
        root = dirs.next().ok_or(LIST)?.locator;
        if dirs.next().is_some() {
            return Err(Failure("driveDuplicate"));
        }
    }
    Ok(Box::new(Scoped { root, provider }))
}

struct Scoped<'a> {
    root: String,
    provider: Box<dyn Folder + 'a>,
}
impl Folder for Scoped<'_> {
    fn root(&self) -> String {
        self.root.clone()
    }
    fn list(&mut self, location: &str) -> Result<Vec<Entry>> {
        self.provider.list(location)
    }
    fn fetch(&mut self, location: &str, transfer: &mut Transfer<'_>) -> Result<()> {
        self.provider.fetch(location, transfer)
    }
    fn range(&mut self, item: &Entry, offset: u64, buf: &mut [u8]) -> Result<()> {
        self.provider.range(item, offset, buf)
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;
    use crate::storage::Native;

    #[test]
    fn cloud_api_saved_root_is_opaque_and_bound_to_its_path() {
        let grant = Grant {
            provider: Kind::Googledrive,
            anchor: None,
            access: Access::Account {
                client: "test".into(),
                secret: "fixture-secret".into(),
                refresh: "fixture-refresh".into(),
                account: "fixture-user".into(),
            },
        };
        let sealed = grant.seal(&Native).unwrap();
        assert!(!sealed.to_string().contains("fixture-"));
        let mut config: Config = serde_json::from_value(sealed).unwrap();
        config.path = "/My books/".into();
        anchor(&Native, &mut config, "root-1".into()).unwrap();
        assert_eq!(config.open(&Native).unwrap().root(), "root-1");
        config.path = "My bookshelf".into();
        assert!(config.open(&Native).is_err());
    }

    #[test]
    fn cloud_grants_are_bound_to_service_and_read_only_below_the_selected_root() {
        let tmp = tempfile::tempdir().unwrap();
        let nested = tmp.path().join("Books");
        std::fs::create_dir(&nested).unwrap();
        std::fs::write(nested.join("A.txt"), b"Book").unwrap();
        for provider in [Kind::Googledrive, Kind::Dropbox, Kind::Onedrive] {
            let grant = Grant {
                anchor: None,
                provider,
                access: Access::Tree(tmp.path().to_string_lossy().into_owned()),
            };
            let data = grant.seal(&Native).unwrap();
            assert!(
                !data.to_string().contains(
                    &tmp.path()
                        .file_name()
                        .unwrap()
                        .to_string_lossy()
                        .to_string()
                )
            );
            let mut cfg: Config = serde_json::from_value(data).unwrap();
            cfg.path = "Books".to_owned();
            let mut drive = cfg.open(&Native).unwrap();
            let items = drive.list(&drive.root()).unwrap();
            assert_eq!(items[0].name, "A.txt");
            let mut buf = [0; 2];
            drive.range(&items[0], 1, &mut buf).unwrap();
            assert_eq!(buf, *b"oo");
            let mut out = Vec::new();
            let mut limit = FILE_LIMIT;
            let mut transfer = Transfer::new(&mut out, &|| false, &mut limit, 4).unwrap();
            drive.fetch(&items[0].locator, &mut transfer).unwrap();
            assert_eq!(out, b"Book");
            cfg.path = "../".into();
            assert!(cfg.open(&Native).is_err());
            cfg.path.clear();
            cfg.provider = if provider == Kind::Onedrive {
                Kind::Dropbox
            } else {
                Kind::Onedrive
            };
            assert!(cfg.open(&Native).is_err());
            cfg.provider = provider;
            cfg.user = "another".into();
            assert!(cfg.open(&Native).is_err());
        }
    }
}
