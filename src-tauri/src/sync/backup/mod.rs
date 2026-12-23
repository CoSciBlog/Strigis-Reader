mod model;
use super::*;
use crate::network::connections::{self, Reference};
use crate::storage::{Native, Storage};
use model::{Archive, restore, snapshot};
use std::collections::BTreeMap;
use std::io::Read;

#[derive(Default)]
pub struct Preview(Mutex<Option<(String, Archive)>>);

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", deny_unknown_fields)]
pub enum Request {
    List,
    Retain {
        count: u32,
    },
    Create {
        categories: BTreeSet<String>,
        portable: Value,
        password: String,
        credentials: bool,
        destination: String,
        folder: Option<Reference>,
    },
    Inspect {
        source: String,
        folder: Option<Reference>,
        password: String,
    },
    Restore {
        ticket: String,
        categories: BTreeSet<String>,
        replace: bool,
        mapping: BTreeMap<String, String>,
        portable: Value,
        credentials: bool,
    },
    Discard {
        ticket: String,
    },
    Pending,
    Acknowledge {
        ticket: String,
    },
}
fn encode(archive: &Archive, password: &str) -> Result<Vec<u8>> {
    require(
        password.is_empty() || (12..=1024).contains(&password.chars().count()),
        "credentials",
    )?;
    archive.check(!password.is_empty())?;
    let payload = serde_json::to_vec(archive).map_err(|_| "invalid")?;
    let result = envelope::encode("backup/v1", password, payload.clone())?;
    require(
        envelope::decode("backup/v1", password, &result)? == payload,
        "invalid",
    )?;
    Ok(result)
}
fn decode(bytes: &[u8], password: &str) -> Result<Archive> {
    require(password.len() <= 4096, "credentials")?;
    let bytes = envelope::decode("backup/v1", password, bytes)?;
    let archive: Archive = serde_json::from_slice(&bytes).map_err(|_| "invalid")?;
    archive.check(!password.is_empty())?;
    Ok(archive)
}
fn prune(db: &Connection) -> Result<()> {
    db.execute("DELETE FROM local_backups WHERE rowid NOT IN (SELECT rowid FROM local_backups ORDER BY rowid DESC LIMIT (SELECT retention FROM storage_policy))",[]).db()?;
    Ok(())
}
fn store(db: &Connection, bytes: &[u8], safety: bool, encrypted: bool) -> Result<()> {
    db.execute(
        "INSERT INTO local_backups VALUES(?,?,?,?,?)",
        params![id(), now(), safety, encrypted, bytes],
    )
    .db()?;
    prune(db)
}
fn list(db: &Connection) -> Result<Value> {
    let rows:String=db.query_row("SELECT json_group_array(json_object('id',id,'stamp',stamp,'safety',safety,'encrypted',encrypted,'size',length(payload)) ORDER BY rowid DESC) FROM local_backups",[],|r|r.get(0)).db()?;
    let retention: u32 = db
        .query_row("SELECT retention FROM storage_policy", [], |r| r.get(0))
        .db()?;
    let accounts:String=db.query_row("SELECT json_group_array(json_object('id',id,'name',json_extract(config,'$.name'))) FROM cloud_profiles WHERE sealed!='' AND json_extract(config,'$.enabled')",[],|r|r.get(0)).db()?;
    Ok(
        json!({"rows":parse::<Value>(&rows)?,"retention":retention,"accounts":parse::<Value>(&accounts)?}),
    )
}
// Resolve the sealed login natively. A backup can use an existing DAV folder
// even when no sync account is configured or enabled.
fn remote(
    app: &tauri::AppHandle,
    db: &Connection,
    destination: &str,
    folder: Option<&Reference>,
    encrypted: bool,
) -> Result<WebDav> {
    if destination == "network" {
        let storage = app.state::<Native>();
        let config = connections::resolve(db, &*storage, folder.ok_or("config")?)
            .map_err(|failure| failure.0)?;
        return WebDav::folder_backup(&config, encrypted);
    }
    let (p, _, blob) = load(db, destination.strip_prefix("dav:").ok_or("config")?)?;
    require(p.enabled, "disabled")?;
    p.validate()?;
    p.network(&platform::network(app))?;
    let secret: Secret = parse(&platform::vault(app, false, &blob)?)?;
    require(secret.binding == p.binding()?, "vault")?;
    Ok(WebDav::new(&p, &secret)?.backup(&p, encrypted))
}
fn replace_remote(remote: &mut dyn Provider, bytes: &[u8], password: &str) -> Result<()> {
    let existing = remote.fetch()?;
    if let Some(ref object) = existing {
        decode(&object.data, password)?;
    }
    remote.replace(existing.as_ref().map(|o| o.tag.as_str()), bytes)
}
fn read(
    app: &tauri::AppHandle,
    db: &Connection,
    source: &str,
    folder: Option<&Reference>,
    password: &str,
) -> Result<Vec<u8>> {
    if source == "file" {
        let native = app.state::<Native>();
        let paths = native.pick("backup").map_err(|_| "access")?;
        let path = paths.first().ok_or("cancelled")?;
        let mut bytes = Vec::new();
        native
            .open(path)
            .map_err(|_| "access")?
            .take(envelope::MAX as u64 + 1)
            .read_to_end(&mut bytes)
            .map_err(|_| "access")?;
        return Ok(bytes);
    }
    if source == "network" || source.starts_with("dav:") {
        return Ok(remote(app, db, source, folder, !password.is_empty())?
            .fetch()?
            .ok_or("folder")?
            .data);
    }
    db.query_row(
        "SELECT payload FROM local_backups WHERE id=?",
        [source],
        |r| r.get(0),
    )
    .db()
}
fn pending(db: &Connection) -> Result<Value> {
    use rusqlite::OptionalExtension;
    let data: Option<(String, String)> = db
        .query_row("SELECT ticket,payload FROM restore_preferences", [], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })
        .optional()
        .db()?;
    if let Some((ticket, payload)) = data {
        Ok(json!({"ticket":ticket,"data":parse::<Value>(&payload)?}))
    } else {
        Ok(Value::Null)
    }
}
fn execute(app: &tauri::AppHandle, request: Request) -> Result<Value> {
    use self::Request::*;
    let cat = app.state::<Catalog>();
    let mut db = database::open(&cat.path).db()?;
    match &request {
        List => return list(&db),
        Pending => return pending(&db),
        Acknowledge { ticket } => {
            db.execute("DELETE FROM restore_preferences WHERE ticket=?", [ticket])
                .db()?;
            return Ok(Value::Null);
        }
        _ => (),
    }
    let _guard = RUN.try_lock().map_err(|_| "busy")?;
    let _task = crate::diagnostics::performance::time("backup");
    crate::diagnostics::journal::capture("debug", "backup.started");
    CANCEL.store(false, Ordering::Release);
    let auth = |seal, data: &str| platform::vault(app, seal, data);
    let state = app.state::<Preview>();
    let mut preview = state.0.lock().map_err(|_| "busy")?;
    match request {
        Retain { count } => {
            require((1..=20).contains(&count), "config")?;
            let tx = db.transaction().db()?;
            tx.execute("UPDATE storage_policy SET retention=?", [count])
                .db()?;
            prune(&tx)?;
            tx.commit().db()?;
            list(&db)
        }
        Create {
            categories,
            portable,
            password,
            credentials,
            destination,
            folder,
        } => {
            require(
                !credentials || !password.is_empty() && categories.contains("sync"),
                "credentials",
            )?;
            let tx = db.transaction().db()?;
            let archive = snapshot(&tx, categories, &portable, credentials, &auth)?;
            tx.commit().db()?;
            let bytes = encode(&archive, &password)?;
            match destination.as_str() {
                "file" => require(
                    crate::storage::save_data(app, "strigis", &bytes)?,
                    "cancelled",
                )?,
                "device" => {
                    let tx = db.transaction().db()?;
                    store(&tx, &bytes, false, !password.is_empty())?;
                    tx.commit().db()?;
                }
                _ => replace_remote(
                    &mut remote(
                        app,
                        &db,
                        &destination,
                        folder.as_ref(),
                        !password.is_empty(),
                    )?,
                    &bytes,
                    &password,
                )?,
            }
            crate::log("info", "backup.created");
            Ok(json!(bytes.len()))
        }
        Inspect {
            source,
            password,
            folder,
        } => {
            *preview = None;
            let archive = decode(
                &read(app, &db, &source, folder.as_ref(), &password)?,
                &password,
            )?;
            let ticket = id();
            let report = archive.describe(&db, &ticket)?;
            *preview = Some((ticket, archive));
            Ok(report)
        }
        Restore {
            ticket,
            categories,
            replace,
            mapping,
            portable,
            credentials,
        } => {
            let _guard = cat.exclusive().map_err(|_| "busy")?;
            let (key, archive) = preview.as_ref().ok_or("changed")?;
            require(ticket == *key, "changed")?;
            let options = model::Options {
                categories,
                replace,
                mapping,
                credentials,
            };
            let result = restore(&mut db, archive, options, &portable, &auth)?;
            *preview = None;
            crate::log("info", "backup.restored");
            Ok(result)
        }
        Discard { ticket } => {
            if preview.as_ref().is_some_and(|(key, _)| key == &ticket) {
                *preview = None;
            }
            Ok(Value::Null)
        }
        _ => Err("invalid"),
    }
}

#[tauri::command]
pub async fn backup(app: tauri::AppHandle, request: Request) -> Result<Value> {
    tauri::async_runtime::spawn_blocking(move || {
        execute(&app, request).inspect_err(|_| log("warn", "backup.operation_failed"))
    })
    .await
    .map_err(|_| "database")?
}
