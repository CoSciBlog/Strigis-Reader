use super::{
    Diagnostics,
    journal::{self, Entry},
};
use crate::{
    catalog::{Catalog, id},
    database,
};
use rusqlite::{Connection, OpenFlags};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    collections::BTreeSet,
    io::{Cursor, Write},
};
use tauri::Manager;

type Result<T> = std::result::Result<T, &'static str>;

#[cfg(windows)]
fn os_version(_: &tauri::AppHandle) -> Option<String> {
    use windows::System::Profile::AnalyticsInfo;
    let code = AnalyticsInfo::VersionInfo()
        .ok()?
        .DeviceFamilyVersion()
        .ok()?
        .to_string()
        .parse::<u64>()
        .ok()?;
    Some(format!(
        "{}.{}.{}.{}",
        code >> 48,
        code >> 32 & 65535,
        code >> 16 & 65535,
        code & 65535
    ))
}
#[cfg(target_os = "android")]
fn os_version(app: &tauri::AppHandle) -> Option<String> {
    app.state::<crate::storage::Native>()
        .invoke::<String>("systemVersion", json!({}))
        .ok()
}
#[cfg(not(any(windows, target_os = "android")))]
fn os_version(_: &tauri::AppHandle) -> Option<String> {
    None
}

fn version_number(s: String) -> Option<String> {
    (!s.is_empty() && s.len() <= 48 && s.bytes().all(|c| c.is_ascii_digit() || c == b'.'))
        .then_some(s)
}
fn dependencies() -> Value {
    let package: Value =
        serde_json::from_str(include_str!("../../../package.json")).unwrap_or_default();
    let mut list = package["dependencies"].clone();
    for line in include_str!("../../Cargo.toml").lines() {
        let Some((name, rest)) = line.split_once(" = ") else {
            continue;
        };
        if let Some((_, version)) = rest.split_once("\"=")
            && let Some(n) = version.split('"').next()
        {
            list[name] = json!(n);
        }
    }
    list
}
pub(super) fn system(app: &tauri::AppHandle) -> Value {
    let base = &app.state::<Diagnostics>().0;
    let config: Value =
        serde_json::from_str(include_str!("../../tauri.conf.json")).unwrap_or_default();
    let mut capabilities = vec!["picker", "offline", "vault", "opds", "webdav", "backup"];
    #[cfg(windows)]
    capabilities.extend(["dpapi", "speechApi", "windowsMemory"]);
    #[cfg(target_os = "android")]
    capabilities.extend(["saf", "keystore", "jobs", "speechApi", "volumeKeys"]);
    let mut facts = json!({
        "version":env!("CARGO_PKG_VERSION"),"build":config["bundle"]["android"]["versionCode"],
        "commit":base["commit"],"built":env!("STRIGIS_BUILT").parse::<u64>().ok(),
        "debug":cfg!(debug_assertions),"architecture":base["architecture"],"runtime":base["runtime"],"schema":base["schema"],
        "platform":base["platform"],"osVersion":os_version(app).and_then(version_number),
        "capabilities":capabilities,"features":["developer","sqliteProfile","localErrors"],
    });
    #[cfg(windows)]
    {
        facts["webview"] = json!(tauri::webview_version().ok().and_then(version_number));
    }
    #[cfg(target_os = "android")]
    {
        facts["webview"] = json!(
            app.state::<crate::storage::Native>()
                .invoke::<String>("webviewVersion", json!({}))
                .ok()
                .and_then(version_number)
        );
    }
    facts
}

// Source table names come only from the compiled migrations. No arbitrary
// schema names, SQL text, error strings or file paths cross the bridge.
pub(super) fn inspect(c: &Catalog) -> rusqlite::Result<Value> {
    let db = Connection::open_with_flags(&c.path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    db.busy_timeout(std::time::Duration::from_secs(3))?;
    db.pragma_update(None, "trusted_schema", false)?;
    let tx = db.unchecked_transaction()?;
    let version: u32 = tx.pragma_query_value(None, "user_version", |r| r.get(0))?;
    let mut tables = std::collections::BTreeMap::new();
    for table in database::MIGRATIONS
        .iter()
        .flat_map(|m| m.lines())
        .filter_map(|line| line.strip_prefix("CREATE TABLE "))
        .filter_map(|line| line.split([' ', '(']).next())
    {
        if !tx.table_exists(None, table)? {
            continue;
        }
        let n: i64 = tx.query_row(&format!("SELECT count(*) FROM \"{table}\""), [], |r| {
            r.get(0)
        })?;
        tables.insert(table, n);
    }
    let integrity: bool = tx.query_row("PRAGMA integrity_check(1)", [], |r| {
        Ok(r.get::<_, String>(0)? == "ok")
    })?;
    let foreign_keys: bool = tx.query_row(
        "SELECT NOT EXISTS(SELECT 1 FROM pragma_foreign_key_check)",
        [],
        |r| r.get(0),
    )?;
    let size = std::fs::metadata(&c.path).ok().map(|m| m.len());
    let latest = database::MIGRATIONS.len();
    Ok(
        json!({"version":version,"size":size,"target":latest,"tables":tables,"ok":integrity&&foreign_keys}),
    )
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Selection {
    pub ids: BTreeSet<i64>,
    pub configuration: bool,
    pub recent: bool,
}
pub(super) fn select(rows: Vec<Entry>, ids: &BTreeSet<i64>) -> Result<Vec<Entry>> {
    if ids.len() > 5000 {
        return Err("limit");
    }
    let chosen: Vec<_> = rows
        .into_iter()
        .filter(|row| ids.contains(&row.id))
        .collect();
    if chosen.len() != ids.len() {
        return Err("changed");
    }
    Ok(chosen)
}
fn payload(
    c: &Catalog,
    system: Value,
    choice: &Selection,
    entries: Vec<Entry>,
    policy: journal::Config,
) -> Result<String> {
    let mut report = json!({"format":1,"system":system,"dependencies":dependencies(),
        "database":inspect(c).map_err(|_|"database")?});
    if choice.configuration {
        let db = Connection::open_with_flags(&c.path, OpenFlags::SQLITE_OPEN_READ_ONLY)
            .map_err(|_| "database")?;
        let (covers, sections): (u32, u32) = db
            .query_row("SELECT covers,sections FROM storage_policy", [], |r| {
                Ok((r.get(0)?, r.get(1)?))
            })
            .map_err(|_| "database")?;
        report["configuration"] =
            json!({"diagnostics":policy,"coverMiB":covers,"sections":sections});
    }
    if choice.recent {
        report["recent"] = json!(entries.iter().take(10).collect::<Vec<_>>())
    }
    report["logs"] = json!(select(entries, &choice.ids)?);
    serde_json::to_string_pretty(&report).map_err(|_| "invalid")
}
pub(super) fn preview(app: &tauri::AppHandle, c: &Catalog, choice: Selection) -> Result<Value> {
    let (entries, policy) = {
        let s = journal::store()?;
        (s.entries(0).map_err(|_| "database")?, s.config)
    };
    let text = payload(c, system(app), &choice, entries, policy)?;
    let key = id();
    let mut s = journal::store()?;
    if !s.config.enabled {
        return Err("disabled");
    }
    s.preview = Some((key.clone(), text.clone()));
    Ok(json!({"ticket":key,"text":text}))
}
pub(super) fn zip(text: &str) -> Result<Vec<u8>> {
    let mut out = zip::ZipWriter::new(Cursor::new(Vec::new()));
    out.start_file("diagnostics.json", zip::write::SimpleFileOptions::default())
        .map_err(|_| "invalid")?;
    out.write_all(text.as_bytes()).map_err(|_| "access")?;
    Ok(out.finish().map_err(|_| "invalid")?.into_inner())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_preview_only_contains_safe_projections() {
        let dir = tempfile::tempdir().unwrap();
        let c = Catalog::new(dir.path().join("private-path.sqlite3"));
        let mut db = database::open(&c.path).unwrap();
        database::migrate(&mut db).unwrap();
        db.execute_batch("INSERT INTO feeds VALUES('private-id','private-label','https://private-host.invalid','private-secret');
            INSERT INTO libraries(id,name) VALUES('private-id','private-title');
            CREATE TABLE private_table(token TEXT);").unwrap();
        let journal = journal::Journal::new(Connection::open_in_memory().unwrap()).unwrap();
        let selection = Selection {
            ids: BTreeSet::new(),
            configuration: false,
            recent: false,
        };
        let text = payload(
            &c,
            json!({"version":env!("CARGO_PKG_VERSION")}),
            &selection,
            vec![],
            journal.config,
        )
        .unwrap();
        assert!(
            !text.contains("private")
                && !text.contains("configuration")
                && !text.contains("recent")
        );
        let doc: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(doc["database"]["tables"]["feeds"], 1);
        assert_eq!(doc["database"]["ok"], true);
        assert!(doc["dependencies"]["rusqlite"].is_string());
        let mut archive = zip::ZipArchive::new(Cursor::new(zip(&text).unwrap())).unwrap();
        assert_eq!(archive.len(), 1);
        assert_eq!(
            std::io::read_to_string(archive.by_name("diagnostics.json").unwrap()).unwrap(),
            text
        );
        assert!(select(vec![], &BTreeSet::from([1])).is_err());
    }
}
