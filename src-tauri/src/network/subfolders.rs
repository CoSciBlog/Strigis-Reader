//! Preview one level without opening every child or retaining plaintext credentials.
use super::*;

pub struct FolderBatch(String);
pub struct Parent {
    config: Config,
    reference: Option<Reference>,
}

fn parent_name(config: &Config, _storage: &dyn Storage) -> Result<String> {
    if let Some(name) = config.path.split('/').rfind(|s| !s.is_empty()) {
        return Ok(name.to_owned());
    }
    match config.provider {
        #[cfg(target_os = "android")]
        Kind::Smb => Ok(_storage.label(&config.server).trim_end_matches('/').into()),
        #[cfg(windows)]
        Kind::Smb => Ok(config
            .server
            .rsplit(['/', '\\'])
            .find(|s| !s.is_empty())
            .unwrap_or_default()
            .into()),
        Kind::Webdav => {
            let url = config.url("https")?;
            let segment = url
                .path()
                .trim_end_matches('/')
                .rsplit('/')
                .next()
                .unwrap_or_default();
            let name = percent_encoding::percent_decode_str(segment).decode_utf8_lossy();
            Ok(if component(&name).is_ok() {
                name.into_owned()
            } else {
                String::new()
            })
        }
        // Account roots have no folder name.
        _ => Ok(String::new()),
    }
}

impl FolderBatch {
    pub fn preview(
        db: &Connection,
        storage: &dyn Storage,
        input: Input,
    ) -> Result<(Self, String, Vec<String>)> {
        let input = input.pick(storage)?;
        let (config, reference) = input.resolve(db, storage)?;
        let (folders, _) = folder_contents(storage, &config)?;
        let parent = parent_name(&config, storage)?;
        let input = reference.map_or(Input::Direct(config), Input::Saved);
        let sealed = storage.vault(true, &serde_json::to_string(&input).map_err(|_| BAD)?)?;
        Ok((Self(sealed), parent, folders))
    }

    pub fn open(&self, db: &Connection, storage: &dyn Storage) -> Result<Parent> {
        let input: Input =
            serde_json::from_str(&storage.vault(false, &self.0)?).map_err(|_| Failure("vault"))?;
        let (config, reference) = input.resolve(db, storage)?;
        Ok(Parent { config, reference })
    }
}

impl Parent {
    pub fn child(&self, name: &str) -> Result<ConnectionDraft> {
        component(name)?;
        let mut config = self.config.clone();
        config.path = connections::join(&config.path, name);
        config.validate()?;
        let reference = self.reference.as_ref().map(|link| Reference {
            connection: link.connection.clone(),
            path: connections::join(&link.path, name),
        });
        Ok(ConnectionDraft {
            name: name.into(),
            config,
            reference,
        })
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;
    use crate::storage::Native;

    #[test]
    fn child_paths_preserve_the_saved_base_and_relative_path() {
        let mut config = Config {
            provider: Kind::Webdav,
            server: "https://example.invalid/B%C3%BCcher/".into(),
            user: String::new(),
            password: String::new(),
            path: String::new(),
            allow_plain_ftp: false,
        };
        assert_eq!(parent_name(&config, &Native).unwrap(), "Bücher");
        config.provider = Kind::Nextcloud;
        config.user = "demo".into();
        config.password = id();
        assert_eq!(parent_name(&config, &Native).unwrap(), "");
        config.path = "/Base/100eBooks/".into();
        assert_eq!(parent_name(&config, &Native).unwrap(), "100eBooks");
        let parent = Parent {
            config,
            reference: Some(Reference {
                connection: id(),
                path: "/100eBooks/".into(),
            }),
        };
        let child = parent.child("100Fachbücher").unwrap();
        assert_eq!(child.config.path, "Base/100eBooks/100Fachbücher");
        assert_eq!(child.reference.unwrap().path, "100eBooks/100Fachbücher");
        assert!(parent.child("../other").is_err());
    }
}
