use serde_json::{Value, json};
use std::path::Path;
use tauri::State;

pub struct Diagnostics(pub Value);

impl Diagnostics {
    pub fn new(schema: u32, dir: &Path, file: &Path, identifier: &str) -> Self {
        // Expose only the known app identifier and the filename, never a user profile.
        let folder = if dir.ends_with(identifier) {
            Path::new("$DATA").join(identifier)
        } else {
            Path::new("$APPDATA").to_path_buf()
        };
        let database = folder.join(file.file_name().unwrap_or_default());
        Self(json!({
            "commit": option_env!("STRIGIS_COMMIT"),
            "architecture": std::env::consts::ARCH,
            "platform": std::env::consts::OS,
            "runtime": format!("Tauri {} · SQLite {}",tauri::VERSION,rusqlite::version()),
            "schema": schema,
            "dataPath": folder,
            "database": database,
            "logLevel": "info",
        }))
    }
}

#[tauri::command]
pub fn diagnostics(state: State<'_, Diagnostics>) -> Value {
    state.0.clone()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn report_only_contains_build_and_schema_data() {
        let dir = Path::new("private-user/io.test");
        let report = Diagnostics::new(42, dir, &dir.join("test.db"), "io.test").0;
        assert_eq!(report["schema"], 42);
        assert_eq!(report["platform"], std::env::consts::OS);
        assert_eq!(report["architecture"], std::env::consts::ARCH);
        assert!(
            report["runtime"]
                .as_str()
                .unwrap()
                .contains(rusqlite::version())
        );
        assert!(!report.to_string().contains("private-user"));
        assert!(report["database"].as_str().unwrap().ends_with("test.db"));
        assert!(report["dataPath"].as_str().unwrap().ends_with("io.test"));
    }
}

pub mod journal;
pub mod performance;
mod support;
use crate::{catalog::Catalog, database, storage, sync};
use serde::Deserialize;
use tauri::Manager;

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", deny_unknown_fields)]
pub enum Request {
    Policy,
    LogDays,
    LogPage {
        day: String,
        before: Option<u64>,
    },
    Configure {
        config: journal::Config,
    },
    Signal {
        kind: Signal,
    },
    System,
    Sample {
        after: i64,
    },
    Check,
    Optimize {
        confirmed: bool,
    },
    Clear {
        confirmed: bool,
    },
    Logs {
        ids: std::collections::BTreeSet<i64>,
        #[serde(default)]
        text: bool,
    },
    Preview {
        selection: support::Selection,
    },
    Save {
        ticket: String,
    },
    Discard,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Signal {
    Mounted,
    Home,
    Libraries,
    Collections,
    Favorites,
    History,
    Statistics,
    Catalogs,
    Settings,
    About,
    Exception,
    Rejection,
    RenderFailed,
    Rebuilt,
    Reloaded,
}

fn execute(app: &tauri::AppHandle, request: Request) -> Result<Value, &'static str> {
    use Request::*;
    match request {
        Policy => return Ok(json!(journal::store()?.config)),
        LogDays => return Ok(json!(journal::store()?.days().map_err(|_| "access")?)),
        LogPage { day, before } => {
            return journal::store()?.page(&day, before).map_err(|_| "access");
        }
        Configure { config } => {
            if !(100..=5000).contains(&config.keep) || config.retention_days > 3650 {
                return Err("invalid");
            }
            let started = {
                let mut j = journal::store()?;
                let started = !j.config.enabled && config.enabled;
                j.configure(config).map_err(|_| "database")?;
                started
            };
            journal::activate(config.enabled);
            if started {
                journal::capture("info", "application.monitor_started");
            }
            return Ok(json!(config));
        }
        _ if !journal::enabled() => return Err("disabled"),
        _ => (),
    }
    let c = app.state::<Catalog>();
    match request {
        Signal { kind } => {
            let (level, event) = match kind {
                self::Signal::Mounted => {
                    performance::ready();
                    ("info", "ui.mounted")
                }
                self::Signal::Home => ("info", "ui.home"),
                self::Signal::Libraries => ("info", "ui.libraries"),
                self::Signal::Collections => ("info", "ui.collections"),
                self::Signal::Favorites => ("info", "ui.favorites"),
                self::Signal::History => ("info", "ui.history"),
                self::Signal::Statistics => ("info", "ui.statistics"),
                self::Signal::Catalogs => ("info", "ui.catalogs"),
                self::Signal::Settings => ("info", "ui.settings"),
                self::Signal::About => ("info", "ui.about"),
                self::Signal::Exception => ("error", "ui.exception"),
                self::Signal::Rejection => ("error", "ui.rejection"),
                self::Signal::RenderFailed => ("error", "reader.render_failed"),
                self::Signal::Rebuilt => ("debug", "reader.rebuilt"),
                self::Signal::Reloaded => ("debug", "reader.reloaded"),
            };
            journal::capture(level, event);
        }
        System => return Ok(support::system(app)),
        Sample { after } => {
            let metrics = performance::snapshot();
            let network = sync::platform::network(app);
            let j = journal::store()?;
            return Ok(
                json!({"metrics":metrics,"network":network,"failed":j.failed,"entries":j.entries(after).map_err(|_|"database")?}),
            );
        }
        Check => {
            let _task = performance::time("integrity");
            let info = support::inspect(&c).map_err(|_| "database")?;
            if info["ok"] == true {
                crate::log("info", "database.checked")
            } else {
                crate::log("error", "database.inconsistent")
            }
            return Ok(info);
        }
        Optimize { confirmed: true } => {
            let _guard = c.exclusive().map_err(|_| "busy")?;
            let db = database::open(&c.path).map_err(|_| "database")?;
            db.execute_batch("PRAGMA optimize=0x10002")
                .map_err(|_| "database")?;
            crate::log("info", "database.optimized");
        }
        Clear { confirmed: true } => {
            journal::store()?.clear().map_err(|_| "database")?;
            performance::clear();
        }
        Logs { ids, text } => {
            if ids.is_empty() {
                return Err("invalid");
            }
            let entries = journal::store()?.entries(0).map_err(|_| "database")?;
            let selected = support::select(entries, &ids)?;
            if text {
                let contents = journal::store()?
                    .text_log(&selected)
                    .map_err(|_| "database")?;
                return storage::save_data(app, "log", &contents).map(Value::Bool);
            }
            let contents = serde_json::to_vec_pretty(&selected).map_err(|_| "invalid")?;
            return storage::save_data(app, "logs", &contents).map(Value::Bool);
        }
        Preview { selection } => return support::preview(app, &c, selection),
        Save { ticket } => {
            let (key, text) = journal::store()?.preview.clone().ok_or("changed")?;
            if key != ticket {
                return Err("changed");
            }
            let saved = storage::save_data(app, "zip", &support::zip(&text)?)?;
            if saved {
                journal::store()?.preview = None;
            }
            return Ok(json!(saved));
        }
        Discard => journal::store()?.preview = None,
        _ => return Err("invalid"),
    }
    Ok(Value::Null)
}
#[tauri::command]
pub async fn developer(app: tauri::AppHandle, request: Request) -> Result<Value, &'static str> {
    tauri::async_runtime::spawn_blocking(move || execute(&app, request))
        .await
        .map_err(|_| "database")?
}
#[test]
fn frontend_cannot_submit_log_text_sql_or_arbitrary_paths() {
    for v in [
        json!({"op":"signal","kind":"exception","message":"secret"}),
        json!({"op":"optimize","confirmed":true,"sql":"SELECT 1"}),
        json!({"op":"save","ticket":"x","path":"file"}),
    ] {
        assert!(serde_json::from_value::<Request>(v).is_err());
    }
}
