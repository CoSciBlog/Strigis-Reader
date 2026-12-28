pub mod backup;
mod book_index;
pub(crate) mod dav;
mod envelope;
pub mod opds;
pub(crate) mod platform;
mod protocol;
mod records;
#[cfg(test)]
mod tests;

use crate::{
    catalog::{Catalog, id},
    database, log,
};
use dav::{Provider, WebDav};
use protocol::{Document, State};
use records::Local;
use rusqlite::{Connection, TransactionBehavior, params};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeSet,
    sync::{
        Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::{Instant, SystemTime, UNIX_EPOCH},
};
use tauri::Manager;

type Result<T> = std::result::Result<T, &'static str>;
trait Sql<T> {
    fn db(self) -> Result<T>;
}
impl<T> Sql<T> for rusqlite::Result<T> {
    fn db(self) -> Result<T> {
        self.map_err(|_| "database")
    }
}
fn parse<T: serde::de::DeserializeOwned>(s: &str) -> Result<T> {
    serde_json::from_str(s).map_err(|_| "invalid")
}
fn hash(bytes: &[u8]) -> String {
    crate::scan::fingerprint(Sha256::new().chain_update(bytes))
}

/// Check a provisional match against the actual bytes at first download.
pub(crate) fn matches_listing(db: &Connection, file: &str, digest: &str) -> rusqlite::Result<bool> {
    db.query_row(
        "SELECT NOT EXISTS(SELECT 1 FROM cloud_profiles p, json_each(p.state,'$.expected') e
        WHERE e.key=?1 AND e.value<>?2)",
        params![file, digest],
        |r| r.get(0),
    )
}
fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as i64
}
fn require(valid: bool, error: &'static str) -> Result<()> {
    if valid { Ok(()) } else { Err(error) }
}
static CANCEL: AtomicBool = AtomicBool::new(false);
static RUN: Mutex<()> = Mutex::new(());
fn check_cancel() -> Result<()> {
    require(!CANCEL.load(Ordering::Acquire), "cancelled")
}

const APP_SCOPE: &str = "*";
const CATEGORIES: [&str; 14] = [
    "progress",
    "bookmarks",
    "highlights",
    "notes",
    "sessions",
    "statistics",
    "goals",
    "profiles",
    "settings",
    "appearance",
    "metadata",
    "collections",
    "favorites",
    "history",
];
#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Profile {
    id: String,
    name: String,
    library: String,
    provider: String,
    server: String,
    directory: String,
    profile: String,
    enabled: bool,
    encrypted: bool,
    timeout: u32,
    interval: u32,
    startup: bool,
    resume: bool,
    on_close: bool,
    wifi: bool,
    mobile: bool,
    categories: BTreeSet<String>,
}
#[derive(Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct Secret {
    user: String,
    password: String,
    passphrase: String,
    #[serde(default)]
    binding: String,
}
impl Profile {
    fn target(&self) -> Result<String> {
        Ok(dav::target(self)?.1)
    }
    fn validate(&self) -> Result<()> {
        require(
            matches!(self.provider.as_str(), "webdav" | "nextcloud")
                && !self.name.trim().is_empty()
                && self.name.len() <= 200
                && (5..=120).contains(&self.timeout)
                && (self.interval == 0 || (15..=1440).contains(&self.interval))
                && !(self.wifi && self.mobile)
                && !self.categories.is_empty()
                && self
                    .categories
                    .iter()
                    .all(|c| CATEGORIES.contains(&c.as_str())),
            "config",
        )?;
        self.target().map(|_| ())
    }
    fn network(&self, network: &str) -> Result<()> {
        require(network != "offline", "offline")?;
        require(
            (!self.wifi || network == "wifi") && (self.mobile || network != "mobile"),
            "policy",
        )
    }
    fn binding(&self) -> Result<String> {
        Ok(hash(
            json!([self.id, self.target()?, self.library])
                .to_string()
                .as_bytes(),
        ))
    }
}

#[derive(Deserialize)]
#[serde(untagged, deny_unknown_fields)]
pub enum FolderTarget {
    Account { id: String, path: String },
    Network(crate::network::connections::Input),
}

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase")]
pub enum Request {
    List {
        portable: Value,
    },
    Browse {
        id: String,
        path: String,
    },
    CreateFolder {
        target: FolderTarget,
        name: String,
    },
    Save {
        config: Box<Profile>,
        secret: Secret,
        connection: Option<String>,
    },
    Remove {
        id: String,
    },
    Run {
        id: String,
        portable: Value,
    },
    Test {
        id: String,
    },
    Cancel,
    Choose {
        id: String,
        key: String,
        choice: String,
        revision: u64,
    },
    Link {
        id: String,
        fingerprint: String,
        file: String,
    },
}
fn load(db: &Connection, id: &str) -> Result<(Profile, State, String)> {
    let (cfg, state, sealed): (String, String, String) = db
        .query_row(
            "SELECT config,state,sealed FROM cloud_profiles WHERE id=?",
            [id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .db()?;
    Ok((parse(&cfg)?, parse(&state)?, sealed))
}
// Copy a login only when the user explicitly creates a separate sync profile.
// Resolve the endpoint and credentials together. Never pair a stored password
// with an address supplied by the webview.
fn apply_connection(
    p: &mut Profile,
    secret: &mut Secret,
    config: crate::network::Config,
) -> Result<()> {
    use crate::network::Kind;
    require(p.id.is_empty(), "config")?;
    p.provider = match config.provider {
        Kind::Nextcloud => "nextcloud",
        Kind::Webdav => "webdav",
        _ => return Err("config"),
    }
    .into();
    p.server = config.server;
    p.directory = config.path;
    secret.user = config.user;
    secret.password = config.password;
    Ok(())
}

fn save(
    db: &Connection,
    mut p: Profile,
    mut secret: Secret,
    protect: &impl Fn(bool, &str) -> Result<String>,
) -> Result<Profile> {
    p.validate()?;
    if p.id.is_empty() {
        p.id = id()
    } else {
        let (old, _, sealed) = load(db, &p.id)?;
        require(
            (p.library == old.library || p.library == APP_SCOPE)
                && p.provider == old.provider
                && p.server == old.server
                && p.profile == old.profile
                && p.encrypted == old.encrypted,
            "config",
        )?;
        if !sealed.is_empty() {
            let previous: Secret = parse(&protect(false, &sealed)?)?;
            require(previous.binding == old.binding()?, "vault")?;
            if secret.user.is_empty() {
                secret.user = previous.user.clone()
            }
            require(secret.user == previous.user, "config")?;
            if secret.password.is_empty() {
                secret.password = previous.password
            }
            if secret.passphrase.is_empty() {
                secret.passphrase = previous.passphrase
            }
        }
    }
    require(
        !secret.user.trim().is_empty()
            && !secret.user.contains([':', '\r', '\n'])
            && secret.user.len() <= 512
            && !secret.password.is_empty()
            && secret.password.len() <= 4096
            && (!p.encrypted || (12..=1024).contains(&secret.passphrase.chars().count())),
        "credentials",
    )?;
    if !p.encrypted {
        secret.passphrase.clear()
    }
    secret.binding = p.binding()?;
    let sealed = protect(true, &json!(secret).to_string())?;
    store_binding(db, p, sealed)
}
fn store_binding(db: &Connection, p: Profile, sealed: String) -> Result<Profile> {
    for candidate in db
        .prepare("SELECT config FROM cloud_profiles WHERE id!=?")
        .db()?
        .query_map([&p.id], |r| r.get::<_, String>(0))
        .db()?
    {
        let other: Profile = parse(&candidate.db()?)?;
        require(p.target()? != other.target()?, "scope")?;
        if p.library == APP_SCOPE || other.library == APP_SCOPE {
            require(!p.enabled || !other.enabled, "scope")?;
            continue;
        }
        require(p.library != other.library, "scope")?;
        for c in ["settings", "appearance", "goals", "profiles"] {
            require(
                !p.categories.contains(c) || !other.categories.contains(c),
                "scope",
            )?;
        }
    }
    db.execute(
        "INSERT INTO cloud_profiles(id,library,target,config,sealed) VALUES(?,?,?,?,?)
      ON CONFLICT(id) DO UPDATE SET config=excluded.config,sealed=excluded.sealed,requested=0,
        library=excluded.library,target=excluded.target,
        state=iif(target=excluded.target,state,'{}'),success=iif(target=excluded.target,success,NULL),
        report=iif(target=excluded.target,report,'{}')",
        params![p.id, (p.library != APP_SCOPE).then_some(&p.library), p.target()?, json!(p).to_string(), sealed],
    )
    .db()?;
    Ok(p)
}
fn update(db: &Connection, p: &Profile, s: &State) -> Result<()> {
    db.execute(
        "UPDATE cloud_profiles SET state=? WHERE id=?",
        params![json!(s).to_string(), p.id],
    )
    .db()?;
    Ok(())
}
fn queue(db: &Connection, p: &Profile, local: &Local, state: &State) -> Result<usize> {
    let changes = local.changes(state);
    let mut current = db
        .prepare_cached("SELECT record,digest FROM cloud_queue WHERE profile=?")
        .db()?
        .query_map([&p.id], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
        })
        .db()?
        .collect::<rusqlite::Result<std::collections::BTreeMap<_, _>>>()
        .db()?;
    let mut add = db.prepare_cached("INSERT INTO cloud_queue(profile,record,digest) VALUES(?,?,?) ON CONFLICT(profile,record) DO UPDATE SET digest=excluded.digest").db()?;
    for (key, value) in &changes {
        if current.remove(key).as_ref() != Some(value) {
            add.execute(params![p.id, key, value]).db()?;
        }
    }
    let mut delete = db
        .prepare_cached("DELETE FROM cloud_queue WHERE profile=? AND record=?")
        .db()?;
    for key in current
        .keys()
        .filter(|k| local.enabled.contains(protocol::category(k)))
    {
        delete.execute(params![p.id, key]).db()?;
    }
    Ok(changes.len())
}
#[derive(Default, Serialize)]
struct Metrics {
    uploaded: usize,
    downloaded: usize,
    bytes: usize,
}
fn transfer(
    db: &mut Connection,
    p: &Profile,
    portable: &Value,
    password: &str,
    provider: &mut dyn Provider,
    metrics: &mut Metrics,
) -> Result<Value> {
    let (_, mut state, _) = load(db, &p.id)?;
    check_cancel()?;
    let object = provider.fetch()?;
    let mut doc = if let Some(source) = &object {
        metrics.bytes = source.data.len();
        let data = envelope::decode(&p.profile, password, &source.data)?;
        serde_json::from_slice::<Document>(&data).map_err(|_| "invalid")?
    } else {
        require(state.generation == 0, "rollback")?;
        Document {
            version: 1,
            profile: p.profile.clone(),
            generation: 0,
            books: Default::default(),
            records: Default::default(),
        }
    };
    require(doc.version == 1 && doc.profile == p.profile, "version")?;
    require(doc.records.len() <= 50000, "limit")?;
    for (key, record) in &doc.records {
        records::validate(key, record)?
    }
    doc.validate_index()?;
    // Resolve listing-only files before generating local rows or tombstones.
    state.books.clone_from(&doc.books);
    let tx = db.transaction().db()?;
    let local = Local::read(&tx, p, &state, portable)?;
    tx.commit().db()?;
    let mut plan = protocol::reconcile(&mut doc, &local, &state)?;
    if plan.uploads > 0 {
        require(doc.records.len() <= 50000, "limit")?;
        let data = envelope::encode(
            &p.profile,
            password,
            serde_json::to_vec(&doc).map_err(|_| "invalid")?,
        )?;
        check_cancel()?;
        provider.replace(object.as_ref().map(|o| o.tag.as_str()), &data)?;
        metrics.uploaded = plan.uploads;
        metrics.bytes = data.len();
    }
    check_cancel()?;
    // Never hold a SQLite writer across network IO. Recheck the source before applying a remote plan.
    let tx = db
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .db()?;
    require(
        local.same(&Local::read(&tx, p, &state, portable)?),
        "changed",
    )?;
    let result = records::apply(&tx, p, &local, &plan.downloads)?;
    // The WebView owns these preferences. A crash or local edit before it accepts a
    // download must not turn stale preferences into a new remote revision.
    for key in plan.downloads.keys().filter(|k| {
        matches!(
            protocol::category(k),
            "profiles" | "appearance" | "settings"
        )
    }) {
        if let Some(new) = plan.state.base.get(key) {
            plan.state.deferred.insert(key.clone(), new.clone());
        }
        if let Some(old) = state.base.get(key) {
            plan.state.base.insert(key.clone(), old.clone());
        } else {
            plan.state.base.remove(key);
        }
    }
    update(&tx, p, &plan.state)?;
    tx.execute("DELETE FROM cloud_queue WHERE profile=?", [&p.id])
        .db()?;
    tx.commit().db()?;
    metrics.downloaded = plan.downloads.len();
    Ok(result)
}
fn pending(
    db: &mut Connection,
    p: &Profile,
    portable: &Value,
    request: bool,
) -> Result<(usize, usize)> {
    let tx = db
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .db()?;
    let (_, mut s, _) = load(&tx, &p.id)?;
    let local = Local::read(&tx, p, &s, portable)?;
    if !portable.is_null() && !s.deferred.is_empty() {
        for (k, v) in std::mem::take(&mut s.deferred) {
            if local.rows.get(&k).is_some_and(|r| r.digest() == v.digest)
                || v.deleted && !local.rows.contains_key(&k)
            {
                s.base.insert(k, v);
            }
        }
        update(&tx, p, &s)?;
    }
    let n = queue(&tx, p, &local, &s)?;
    if request {
        tx.execute("UPDATE cloud_profiles SET requested=1 WHERE id=?", [&p.id])
            .db()?;
    }
    tx.commit().db()?;
    Ok((n, local.ambiguous.len()))
}
fn run(
    db: &mut Connection,
    id: &str,
    portable: Value,
    test: bool,
    network: &str,
    unlock: &impl Fn(&str) -> Result<String>,
) -> Result<Value> {
    let (p, _, sealed) = load(db, id)?;
    p.validate()?;
    require(test || p.enabled, "disabled")?;
    let started = Instant::now();
    let _task = crate::diagnostics::performance::time(if test { "probe" } else { "sync" });
    crate::diagnostics::journal::capture("debug", "sync.started");
    if !test {
        pending(db, &p, &portable, true)?;
    }
    let mut metrics = Metrics::default();
    let mut status = (None, 0);
    let operation = (|| {
        p.network(network)?;
        let secret: Secret = parse(&unlock(&sealed)?)?;
        require(
            secret.binding == p.binding()? && p.encrypted != secret.passphrase.is_empty(),
            "vault",
        )?;
        let mut provider = WebDav::new(&p, &secret)?;
        let result = if test {
            provider.probe().map(|_| Value::Null)
        } else {
            transfer(
                db,
                &p,
                &portable,
                &secret.passphrase,
                &mut provider,
                &mut metrics,
            )
        };
        status = provider.status();
        result
    })();
    let (_, state, _) = load(db, id)?;
    let conflict_count = state.conflicts.len() + state.missing.len();
    let code = match &operation {
        Ok(_) if test => "tested",
        Ok(_) if conflict_count > 0 => "review",
        Ok(_) => "ok",
        Err(e) => *e,
    };
    let stamp = now();
    let report = json!({"at":stamp,"duration":started.elapsed().as_millis(),"http":status.0,"retries":status.1,"result":code,"metrics":metrics});
    let tx = db.transaction().db()?;
    tx.execute(
        "UPDATE cloud_profiles SET report=?,success=iif(?, ?,success),
      requested=iif(?,requested,?) WHERE id=?",
        params![
            report.to_string(),
            code == "ok",
            stamp,
            test,
            matches!(
                code,
                "offline" | "policy" | "temporary" | "timeout" | "network" | "changed"
            ),
            id
        ],
    )
    .db()?;
    tx.execute(
        "INSERT INTO cloud_events VALUES(?,?,?,?,?,?)",
        params![id, stamp, code, status.0, status.1, test],
    )
    .db()?;
    tx.execute(
        "DELETE FROM cloud_events WHERE profile=?1 AND rowid NOT IN
      (SELECT rowid FROM cloud_events WHERE profile=?1 ORDER BY rowid DESC LIMIT 40)",
        [id],
    )
    .db()?;
    tx.commit().db()?;
    if operation.is_err() {
        if matches!(
            code,
            "network" | "timeout" | "offline" | "temporary" | "tls"
        ) {
            crate::diagnostics::journal::capture("warn", "network.failed")
        }
        log("warn", "sync.failed")
    } else {
        log("info", "sync.completed")
    }
    operation
}
fn list(db: &mut Connection, portable: &Value) -> Result<Value> {
    let ids = db
        .prepare("SELECT id FROM cloud_profiles ORDER BY rowid")
        .db()?
        .query_map([], |r| r.get::<_, String>(0))
        .db()?
        .collect::<rusqlite::Result<Vec<_>>>()
        .db()?;
    let mut items = Vec::new();
    for id in ids {
        let (p, state, sealed) = load(db, &id)?;
        let (n, ambiguous) = pending(db, &p, portable, false)?;
        let info:String=db.query_row("SELECT json_object('success',success,'requested',requested,'report',json(report)) FROM cloud_profiles WHERE id=?",[&id],|r|r.get(0)).db()?;
        let mut item: Value = parse(&info)?;
        item["config"] = json!(p);
        item["needsLogin"] = json!(sealed.is_empty());
        item["pending"] = json!(n);
        item["ambiguous"] = json!(ambiguous);
        item["conflicts"] = json!(
            state
                .conflicts
                .iter()
                .filter(|v| p.categories.contains(protocol::category(&v.key)))
                .collect::<Vec<_>>()
        );
        item["missing"] = json!(
            state
                .missing
                .values()
                .map(|b| {
                    let mut value = json!(b);
                    if let Some(h) = state.books.get(&b.fingerprint) {
                        value["name"] = json!(h.name);
                    }
                    if let Some(preview) = state.previews.get(&b.fingerprint) {
                        value["preview"] = json!(preview);
                    }
                    value
                })
                .collect::<Vec<_>>()
        );
        if !state.missing.is_empty() || !state.conflicts.is_empty() {
            item["files"] = json!(
                records::files(db, &p)?
                    .into_values()
                    .map(|f| {
                        let mut value = json!(f);
                        if let Some(h) = f.hint {
                            value["name"] = json!(h.name);
                        }
                        value
                    })
                    .collect::<Vec<_>>()
            );
        }
        let logs:String=db.query_row("SELECT json_group_array(json_object('at',stamp,'result',result,'http',http,'retries',retries,'probe',probe) ORDER BY rowid DESC) FROM cloud_events WHERE profile=?",[&id],|r|r.get(0)).db()?;
        item["events"] = parse(&logs)?;
        items.push(item);
    }
    Ok(json!(items))
}
fn account_folder(
    db: &Connection,
    app: &tauri::AppHandle,
    id: &str,
    path: String,
) -> Result<crate::network::Config> {
    let (p, _, sealed) = load(db, id)?;
    let secret: Secret = parse(&platform::vault(app, false, &sealed)?)?;
    require(secret.binding == p.binding()?, "vault")?;
    let provider = match p.provider.as_str() {
        "nextcloud" => crate::network::Kind::Nextcloud,
        "webdav" => crate::network::Kind::Webdav,
        _ => return Err("config"),
    };
    Ok(crate::network::Config {
        provider,
        server: p.server,
        path,
        user: secret.user,
        password: secret.password,
        allow_plain_ftp: false,
    })
}

#[tauri::command]
pub async fn cloud(app: tauri::AppHandle, request: Request) -> Result<Value> {
    if matches!(request, Request::Cancel) {
        CANCEL.store(true, Ordering::Release);
        return Ok(Value::Null);
    }
    tauri::async_runtime::spawn_blocking(move || {
        // A periodic Android job may start immediately after saving an account.
        // Let refresh wait for its result without submitting a duplicate operation.
        let _guard = if matches!(request, Request::List { .. }) {
            RUN.lock().map_err(|_| "busy")?
        } else {
            RUN.try_lock().map_err(|_| "busy")?
        };
        CANCEL.store(false, Ordering::Release);
        let catalog = app.state::<Catalog>();
        let mut db = database::open(&catalog.path).db()?;
        let vault = |protect: bool, data: &str| platform::vault(&app, protect, data);
        match request {
            Request::List { portable } => {
                let mut accounts = list(&mut db, &portable)?;
                for account in accounts.as_array_mut().ok_or("database")? {
                    let p: Profile =
                        serde_json::from_value(account["config"].clone()).map_err(|_| "config")?;
                    if p.enabled
                        && p.interval > 0
                        && platform::schedule(&app, &p, &catalog.path).is_err()
                    {
                        account["scheduleError"] = json!(true);
                    }
                }
                Ok(accounts)
            }
            Request::Browse { id, path } => {
                let storage = app.state::<crate::storage::Native>();
                let config = account_folder(&db, &app, &id, path)?;
                crate::network::browse(&*storage, &config).map_err(|e| e.0)
            }
            Request::CreateFolder { target, name } => {
                use crate::network::connections::{self, Input};
                let config = match target {
                    FolderTarget::Account { id, path } => account_folder(&db, &app, &id, path)?,
                    FolderTarget::Network(Input::Direct(config)) => config,
                    FolderTarget::Network(Input::Saved(link)) => {
                        let storage = app.state::<crate::storage::Native>();
                        connections::resolve(&db, &*storage, &link).map_err(|e| e.0)?
                    }
                };
                crate::network::create_dav_folder(&config, &name).map_err(|e| e.0)?;
                Ok(Value::Null)
            }
            Request::Save {
                mut config,
                mut secret,
                connection,
            } => {
                config.library = APP_SCOPE.into();
                if config.id.is_empty() {
                    config.profile = "reading".into();
                }
                config.interval = 0;
                config.timeout = 30;
                config.startup = true;
                config.resume = true;
                config.on_close = true;
                if let Some(connection) = connection {
                    let storage = app.state::<crate::storage::Native>();
                    let link = crate::network::connections::Reference {
                        connection,
                        path: config.directory.clone(),
                    };
                    let login = crate::network::connections::resolve(&db, &*storage, &link)
                        .map_err(|failure| failure.0)?;
                    apply_connection(&mut config, &mut secret, login)?;
                }
                let tx = db.transaction().db()?;
                let moved = !config.id.is_empty()
                    && load(&tx, &config.id)?.0.target()? != config.target()?;
                let p = save(&tx, *config, secret, &vault)?;
                if moved {
                    tx.execute("DELETE FROM cloud_events WHERE profile=?", [&p.id])
                        .db()?;
                    tx.execute("DELETE FROM cloud_queue WHERE profile=?", [&p.id])
                        .db()?;
                }
                tx.commit().db()?;
                platform::schedule(&app, &p, &catalog.path)?;
                Ok(json!(p.id))
            }
            Request::Run { id, portable } => run(
                &mut db,
                &id,
                portable,
                false,
                &platform::network(&app),
                &|s| vault(false, s),
            ),
            Request::Test { id } => run(
                &mut db,
                &id,
                Value::Null,
                true,
                &platform::network(&app),
                &|s| vault(false, s),
            ),
            Request::Remove { id } => {
                let (mut p, _, _) = load(&db, &id)?;
                p.enabled = false;
                platform::schedule(&app, &p, &catalog.path)?;
                db.execute("DELETE FROM cloud_profiles WHERE id=?", [id])
                    .db()?;
                Ok(Value::Null)
            }
            Request::Choose {
                id,
                key,
                choice,
                revision,
            } => {
                let (p, mut state, _) = load(&db, &id)?;
                let item = state
                    .conflicts
                    .iter_mut()
                    .find(|c| c.key == key && c.revision == revision)
                    .ok_or("changed")?;
                require(
                    matches!(choice.as_str(), "local" | "remote")
                        || choice == "merge" && item.merge,
                    "invalid",
                )?;
                item.choice = choice;
                update(&db, &p, &state)?;
                Ok(Value::Null)
            }
            Request::Link {
                id,
                fingerprint,
                file,
            } => {
                let (p, mut state, _) = load(&db, &id)?;
                let files = records::files(&db, &p)?;
                let remote = state.missing.get(&fingerprint).ok_or("changed")?;
                let local = files.get(&file).ok_or("edition")?;
                require(
                    local.identity.format == remote.format
                        && !state.links.values().any(|f| f == &file)
                        && !files.values().any(|f| f.stored == fingerprint),
                    "edition",
                )?;
                state.links.insert(fingerprint, file);
                update(&db, &p, &state)?;
                Ok(Value::Null)
            }
            Request::Cancel => Ok(Value::Null),
        }
    })
    .await
    .map_err(|_| "database")?
}
