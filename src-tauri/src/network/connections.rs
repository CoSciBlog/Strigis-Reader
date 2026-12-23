//! Device-wide connections. A library stores a sealed reference and a relative
//! path. Only native code resolves that reference into credentials.
use super::*;
use rusqlite::OptionalExtension;

#[derive(Serialize, Deserialize)]
struct Saved {
    id: String,
    config: Config,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Reference {
    pub connection: String,
    pub path: String,
}

// The direct shape is also the on-disk format of pre-existing library sources.
#[derive(Serialize, Deserialize)]
#[serde(untagged)]
pub enum Input {
    Direct(Config),
    Saved(Reference),
}

impl Input {
    // Replace untrusted Android share addresses with a native document-tree grant.
    pub(super) fn pick(self, storage: &dyn Storage) -> Result<Self> {
        match self {
            Self::Direct(config) => pick_system(storage, config).map(Self::Direct),
            Self::Saved(_) => Ok(self),
        }
    }

    pub(super) fn resolve(
        self,
        db: &Connection,
        storage: &dyn Storage,
    ) -> Result<(Config, Option<Reference>)> {
        match self {
            Self::Direct(config) => Ok((config, None)),
            Self::Saved(link) => Ok((resolve(db, storage, &link)?, Some(link))),
        }
    }
}

pub(super) fn join(base: &str, path: &str) -> String {
    [base.trim_matches('/'), path.trim_matches('/')]
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("/")
}

const MISSING: Failure = Failure("connectionMissing");
fn valid_name(name: &str) -> Result<&str> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > 100 || name.chars().any(char::is_control) {
        return Err(Failure("connectionName"));
    }
    Ok(name)
}

pub fn save(db: &Connection, storage: &dyn Storage, name: &str, config: Config) -> Result<Value> {
    let name = valid_name(name)?;
    let mut config = pick_system(storage, config)?;
    check_root(storage, &mut config)?;
    let key = id();
    let provider = json!(config.provider);
    let can_sync = matches!(config.provider, Kind::Webdav | Kind::Nextcloud)
        && !config.user.is_empty()
        && !config.password.is_empty();
    let data = serde_json::to_string(&Saved {
        id: key.clone(),
        config,
    })
    .map_err(|_| BAD)?;
    let sealed = storage.vault(true, &data)?;
    if db.execute(
        "INSERT OR IGNORE INTO network_connections(id,name,provider,can_sync,sealed) VALUES(?,?,?,?,?)",
        params![key,name,provider.as_str(),can_sync,sealed],
    )? == 0 {
        return Err(Failure("connectionName"));
    }
    Ok(json!(key))
}

pub fn rename(db: &Connection, key: &str, name: &str) -> Result<()> {
    if db.execute(
        "UPDATE OR IGNORE network_connections SET name=? WHERE id=?",
        params![valid_name(name)?, key],
    )? == 0
    {
        return Err(Failure("connectionName"));
    }
    Ok(())
}

pub fn remove(db: &Connection, key: &str) -> Result<()> {
    if db.execute(
        "DELETE FROM network_connections WHERE id=?1 AND NOT EXISTS
        (SELECT 1 FROM network_links WHERE connection=?1)",
        [key],
    )? == 0
    {
        return Err(Failure("connectionInUse"));
    }
    Ok(())
}

pub(crate) fn resolve(
    db: &Connection,
    storage: &dyn Storage,
    reference: &Reference,
) -> Result<Config> {
    let sealed: String = db
        .query_row(
            "SELECT sealed FROM network_connections WHERE id=?",
            [&reference.connection],
            |r| r.get(0),
        )
        .optional()?
        .ok_or(MISSING)?;
    let saved: Saved =
        serde_json::from_str(&storage.vault(false, &sealed)?).map_err(|_| Failure("vault"))?;
    if saved.id != reference.connection {
        return Err(Failure("vault"));
    }
    let mut config = saved.config;
    config.path = join(&config.path, &reference.path);
    config.validate()?;
    Ok(config)
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;
    use crate::{database, storage::Native};

    #[test]
    fn saved_login_preserves_root_and_rejects_rebinding() {
        let mut db = Connection::open_in_memory().unwrap();
        database::migrate(&mut db).unwrap();
        let key = id();
        let saved = Saved {
            id: key.clone(),
            config: Config {
                server: "https://cloud.example".into(),
                provider: Kind::Nextcloud,
                path: "/Base/".into(),
                user: "reader".into(),
                password: id(),
                allow_plain_ftp: false,
            },
        };
        let sealed = Native
            .vault(true, &serde_json::to_string(&saved).unwrap())
            .unwrap();
        for (alias, name) in [(&key, "First"), (&id(), "Second")] {
            db.execute(
                "INSERT INTO network_connections VALUES(?,?,'nextcloud',1,?)",
                params![alias, name, sealed],
            )
            .unwrap();
            let link = Reference {
                connection: alias.clone(),
                path: "/Novels/".into(),
            };
            let result = resolve(&db, &Native, &link);
            if *alias == key {
                let config = result.unwrap();
                assert_eq!(config.path, "Base/Novels");
                assert_eq!(config.password, saved.config.password);
            } else {
                assert!(matches!(result, Err(Failure("vault"))));
            }
        }
        assert!(
            serde_json::from_value::<Input>(
                json!({"connection":key,"path":"","server":"https://other.invalid"})
            )
            .is_err()
        );
    }
}
