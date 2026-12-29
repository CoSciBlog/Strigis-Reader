mod daily;
use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
use std::sync::{
    Mutex, OnceLock,
    atomic::{AtomicBool, Ordering},
};
use std::time::{SystemTime, UNIX_EPOCH};

pub(super) fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as i64
}

#[derive(Clone, Copy, Serialize, Deserialize, PartialEq, PartialOrd, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    Trace,
    Debug,
    Info,
    Warn,
    Error,
}
impl Level {
    fn code(self) -> &'static str {
        match self {
            Self::Trace => "trace",
            Self::Debug => "debug",
            Self::Info => "info",
            Self::Warn => "warn",
            Self::Error => "error",
        }
    }
    fn parse(level: &str) -> Option<Self> {
        match level {
            "trace" => Some(Self::Trace),
            "debug" => Some(Self::Debug),
            "info" => Some(Self::Info),
            "warn" => Some(Self::Warn),
            "error" => Some(Self::Error),
            _ => None,
        }
    }
}

// The same allowlist is applied on write AND read, including after an upgrade.
// No free-form payloads, panic text, identifiers, native paths or SQL.
fn subsystem(event: &str) -> Option<&'static str> {
    Some(match event {
        "startup.failed"
        | "application.panic"
        | "application.ready"
        | "application.monitor_started" => "application",
        "ui.exception" | "ui.rejection" | "ui.mounted" | "ui.route" | "ui.home"
        | "ui.libraries" | "ui.collections" | "ui.favorites" | "ui.history" | "ui.statistics"
        | "ui.catalogs" | "ui.settings" | "ui.about" => "ui",
        "reader.speech_failed" => "tts",
        "reader.control_failed"
        | "reader.opened"
        | "reader.failed"
        | "reader.part_failed"
        | "reader.render_failed"
        | "reader.reloaded"
        | "reader.rebuilt"
        | "progress.save_failed"
        | "session.shutdown_failed"
        | "session.shutdown_timeout"
        | "session.closed"
        | "session.started"
        | "session.background"
        | "session.sleep"
        | "session.idle"
        | "sessions.recovered"
        | "bookmark.restored"
        | "annotation.anchor_unavailable"
        | "activity.failed"
        | "statistics.calculated"
        | "statistics.loaded" => "reader",
        "library.operation_failed"
        | "cover.generated"
        | "cover.failed"
        | "metadata.invalid"
        | "metadata.read"
        | "import.failed"
        | "libraries.created"
        | "scan.started"
        | "scan.failed"
        | "scan.duplicate"
        | "scan.cancelled"
        | "scan.finished"
        | "scan.unsupported"
        | "scan.depth_limit" => "library",
        "database.migration_failed"
        | "database.failed"
        | "database.inconsistent"
        | "database.checked"
        | "database.optimized"
        | "database.slow" => "database",
        "sync.failed" | "sync.completed" | "sync.started" => "synchronization",
        "network.cached"
        | "network.evicted"
        | "network.eviction_failed"
        | "network.started"
        | "network.failed"
        | "update.access_denied"
        | "update.integrity_failed"
        | "update.check_failed"
        | "update.download_failed" => "network",
        "catalog.operation_failed" | "catalog.request" => "opds",
        "backup.operation_failed" | "backup.started" | "backup.created" | "backup.restored" => {
            "backup"
        }
        "storage.failed"
        | "storage.ready"
        | "permission.missing"
        | "storage.maintenance"
        | "update.install_failed" => "storage",
        "android.ready" | "android.job_failed" | "android.job_finished" => "android",
        "windows.ready" => "windows",
        _ => return None,
    })
}

#[derive(Serialize, Deserialize, Clone, Copy)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub enabled: bool,
    pub level: Level,
    pub keep: u32,
    #[serde(default, rename = "retentionDays")]
    pub retention_days: u32,
}
#[derive(Serialize)]
pub(super) struct Entry {
    pub id: i64,
    pub at: i64,
    level: Level,
    subsystem: &'static str,
    event: String,
}
pub(super) struct Journal {
    db: Connection,
    daily: daily::Daily,
    pub config: Config,
    pub preview: Option<(String, String)>,
    pub failed: bool,
}
impl Journal {
    pub fn text_log(&self, entries: &[Entry]) -> rusqlite::Result<Vec<u8>> {
        use std::fmt::Write;
        let mut text = format!(
            "Strigis Reader {} | {} {} | UTC\n",
            env!("CARGO_PKG_VERSION"),
            std::env::consts::OS,
            std::env::consts::ARCH
        );
        let mut stamp = self
            .db
            .prepare_cached("SELECT strftime('%Y-%m-%dT%H:%M:%fZ', ? / 1000.0, 'unixepoch')")?;
        for entry in entries.iter().rev() {
            let at: String = stamp.query_row([entry.at], |row| row.get(0))?;
            writeln!(
                text,
                "{at} [{}] {} {}",
                entry.level.code(),
                entry.subsystem,
                entry.event
            )
            .expect("writing to string");
        }
        Ok(text.into_bytes())
    }

    pub fn new(db: Connection) -> rusqlite::Result<Self> {
        db.execute_batch("PRAGMA journal_mode=WAL;
        PRAGMA synchronous=NORMAL;
        PRAGMA trusted_schema=OFF;
        PRAGMA secure_delete=ON;
        CREATE TABLE IF NOT EXISTS policy(id INTEGER PRIMARY KEY CHECK(id=1),enabled INTEGER NOT NULL,level TEXT NOT NULL,keep INTEGER NOT NULL CHECK(keep BETWEEN 100 AND 5000)) STRICT;
        INSERT OR IGNORE INTO policy VALUES(1,0,'info',500);
        CREATE TABLE IF NOT EXISTS daily_policy(id INTEGER PRIMARY KEY CHECK(id=1),days INTEGER NOT NULL CHECK(days BETWEEN 0 AND 3650)) STRICT;
        INSERT OR IGNORE INTO daily_policy VALUES(1,0);
        CREATE TABLE IF NOT EXISTS events(id INTEGER PRIMARY KEY AUTOINCREMENT,stamp INTEGER NOT NULL,level TEXT NOT NULL,event TEXT NOT NULL) STRICT;")?;
        let config = db.query_row(
            "SELECT enabled,level,keep,(SELECT days FROM daily_policy WHERE id=1) FROM policy WHERE id=1",
            [],
            |r| {
                Ok(Config {
                    enabled: r.get(0)?,
                    level: Level::parse(&r.get::<_, String>(1)?)
                        .ok_or(rusqlite::Error::InvalidQuery)?,
                    keep: r.get(2)?,
                    retention_days: r.get(3)?,
                })
            },
        )?;
        let mut daily = daily::Daily::new(&db);
        let failed = daily
            .rotate(&db, now(), config.retention_days, true)
            .is_err();
        Ok(Self {
            daily,
            db,
            config,
            preview: None,
            failed,
        })
    }
    pub fn days(&mut self) -> std::io::Result<Vec<String>> {
        self.daily
            .rotate(&self.db, now(), self.config.retention_days, true)?;
        self.daily.list()
    }
    pub fn page(&self, day: &str, before: Option<u64>) -> std::io::Result<serde_json::Value> {
        self.daily.page(day, before)
    }
    pub fn configure(&mut self, c: Config) -> rusqlite::Result<()> {
        let tx = self.db.transaction()?;
        tx.execute(
            "UPDATE policy SET enabled=?,level=?,keep=?",
            params![c.enabled, c.level.code(), c.keep],
        )?;
        tx.execute(
            "DELETE FROM events WHERE id <= (SELECT max(id) FROM events)-?",
            [c.keep],
        )?;
        tx.execute("UPDATE daily_policy SET days=?", [c.retention_days])?;
        // A broken log directory must never prevent switching off monitoring.
        if self.config.retention_days != c.retention_days {
            self.daily
                .rotate(&tx, now(), c.retention_days, true)
                .map_err(|_| rusqlite::Error::InvalidQuery)?;
        }
        tx.commit()?;
        self.config = c;
        self.preview = None;
        Ok(())
    }
    fn push(&mut self, level: Level, event: &str) -> rusqlite::Result<()> {
        if !self.config.enabled || level < self.config.level || subsystem(event).is_none() {
            return Ok(());
        }
        let at = now();
        let tx = self.db.transaction()?;
        tx.prepare_cached("INSERT INTO events(stamp,level,event) VALUES(?,?,?)")?
            .execute(params![at, level.code(), event])?;
        tx.prepare_cached("DELETE FROM events WHERE id<=?")?
            .execute([tx.last_insert_rowid() - i64::from(self.config.keep)])?;
        tx.commit()?;
        self.daily
            .append(&self.db, at, level, event, self.config.retention_days)
            .map_err(|_| rusqlite::Error::InvalidQuery)
    }
    pub fn entries(&self, after: i64) -> rusqlite::Result<Vec<Entry>> {
        let mut stmt = self.db.prepare_cached(
            "SELECT id,stamp,level,event FROM events WHERE id>? ORDER BY id DESC LIMIT ?",
        )?;
        let mut rows = stmt.query(params![after, self.config.keep])?;
        let mut out = vec![];
        while let Some(row) = rows.next()? {
            let event: String = row.get(3)?;
            if let (Some(subsystem), Some(level)) =
                (subsystem(&event), Level::parse(&row.get::<_, String>(2)?))
            {
                out.push(Entry {
                    id: row.get(0)?,
                    at: row.get(1)?,
                    level,
                    subsystem,
                    event,
                })
            }
        }
        Ok(out)
    }
    pub fn clear(&mut self) -> rusqlite::Result<()> {
        self.daily
            .remove(None)
            .map_err(|_| rusqlite::Error::InvalidQuery)?;
        self.db.execute("DELETE FROM events", [])?;
        self.preview = None;
        self.failed = false;
        Ok(())
    }
}

static ACTIVE: AtomicBool = AtomicBool::new(false);
static STORE: OnceLock<Mutex<Journal>> = OnceLock::new();
pub fn enabled() -> bool {
    ACTIVE.load(Ordering::Acquire)
}
pub(super) fn store() -> Result<std::sync::MutexGuard<'static, Journal>, &'static str> {
    STORE
        .get()
        .ok_or("database")?
        .lock()
        .map_err(|_| "database")
}
pub(super) fn activate(on: bool) {
    ACTIVE.store(on, Ordering::Release);
    if !on {
        super::performance::clear()
    }
}
pub fn initialize(dir: &std::path::Path) {
    if STORE.get().is_some() {
        return;
    }
    let path = dir.join("strigis-diagnostics.sqlite3");
    if path.is_symlink() {
        return;
    }
    if let Ok(j) = Connection::open(path).and_then(Journal::new) {
        let enabled = j.config.enabled;
        if STORE.set(Mutex::new(j)).is_ok() {
            activate(enabled);
        }
    }
}
pub fn capture(level: &str, event: &'static str) {
    if !enabled() {
        return;
    }
    if let (Ok(mut j), Some(level)) = (store(), Level::parse(level))
        && j.push(level, event).is_err()
    {
        j.failed = true
    }
}
pub fn hook() {
    std::panic::set_hook(Box::new(|_| {
        // Never format the panic payload. Avoid locking recursively while unwinding.
        if enabled()
            && let Some(s) = STORE.get()
            && let Ok(mut j) = s.try_lock()
        {
            let _ = j.push(Level::Error, "application.panic");
        }
        eprintln!("application.panic");
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn text_export_is_chronological_and_excludes_private_or_unselected_rows() {
        let j = Journal::new(Connection::open_in_memory().unwrap()).unwrap();
        j.db.execute_batch(
            "INSERT INTO events(stamp,level,event) VALUES
            (1000,'warn','update.access_denied'),(1100,'info','ui.mounted'),
            (1200,'error','private token'),(2001,'error','update.integrity_failed')",
        )
        .unwrap();
        let rows = j.entries(0).unwrap();
        assert_eq!(rows.len(), 3);
        let chosen = super::super::support::select(rows, &[1, 4].into()).unwrap();
        let text = String::from_utf8(j.text_log(&chosen).unwrap()).unwrap();
        assert_eq!(
            text.lines().skip(1).collect::<Vec<_>>(),
            [
                "1970-01-01T00:00:01.000Z [warn] network update.access_denied",
                "1970-01-01T00:00:02.001Z [error] network update.integrity_failed"
            ]
        );
    }
    #[test]
    fn daily_files_are_private_paged_and_expire_only_when_requested() {
        let dir = tempfile::tempdir().unwrap();
        let open = || Journal::new(Connection::open(dir.path().join("test.db")).unwrap()).unwrap();
        let mut j = open();
        j.push(Level::Error, "ui.exception").unwrap();
        assert!(j.days().unwrap().is_empty());
        let mut config = Config {
            enabled: true,
            level: Level::Info,
            keep: 100,
            retention_days: 0,
        };
        j.configure(config).unwrap();
        j.push(Level::Trace, "ui.route").unwrap();
        j.push(Level::Error, "private path").unwrap();
        assert!(j.days().unwrap().is_empty());
        for _ in 0..400 {
            j.push(Level::Info, "ui.route").unwrap();
        }
        j.push(Level::Error, "ui.exception").unwrap();
        let day = j.days().unwrap().pop().unwrap();
        let root = dir.path().join("diagnostic-logs");
        let file = root.join(format!("{day}.log"));
        assert!(!std::fs::read_to_string(&file).unwrap().contains("private"));
        let page = j.page(&day, None).unwrap();
        assert_eq!(page["entries"][0]["event"], "ui.exception");
        let older = j
            .page(&day, Some(page["before"].as_u64().unwrap()))
            .unwrap();
        assert_eq!(
            page["entries"].as_array().unwrap().len() + older["entries"].as_array().unwrap().len(),
            401
        );
        assert!(j.page("../test.db", None).is_err());
        let old = root.join("2000-01-01.log");
        std::fs::write(&old, "malicious text").unwrap();
        std::fs::write(root.join("other.log"), "keep").unwrap();
        assert!(
            j.page("2000-01-01", None).unwrap()["entries"]
                .as_array()
                .unwrap()
                .is_empty()
        );
        drop(j);
        let mut j = open();
        assert_eq!(j.days().unwrap().len(), 2);
        config.retention_days = 1;
        j.configure(config).unwrap();
        assert!(!old.exists() && file.exists());
        drop(j);
        let mut j = open();
        assert_eq!(j.config.retention_days, 1);
        j.clear().unwrap();
        assert!(!file.exists() && root.join("other.log").exists());
    }
    #[test]
    fn monitoring_can_stop_even_if_the_log_directory_is_unavailable() {
        let dir = tempfile::tempdir().unwrap();
        let mut j = Journal::new(Connection::open(dir.path().join("test.db")).unwrap()).unwrap();
        let mut config = Config {
            enabled: true,
            level: Level::Info,
            keep: 100,
            retention_days: 1,
        };
        j.configure(config).unwrap();
        let path = dir.path().join("diagnostic-logs");
        std::fs::remove_dir(&path).unwrap();
        std::fs::write(&path, "unavailable").unwrap();
        assert!(j.push(Level::Info, "ui.home").is_err());
        config.enabled = false;
        j.configure(config).unwrap();
        assert!(!j.config.enabled);
    }
    #[test]
    fn disabled_rotation_filter_restart_and_purge() {
        let dir = tempfile::tempdir().unwrap();
        let open = || Journal::new(Connection::open(dir.path().join("test.db")).unwrap()).unwrap();
        let mut j = open();
        j.push(Level::Error, "ui.exception").unwrap();
        assert!(j.entries(0).unwrap().is_empty());
        j.configure(Config {
            enabled: true,
            level: Level::Warn,
            keep: 100,
            retention_days: 0,
        })
        .unwrap();
        for _ in 0..110 {
            j.push(Level::Warn, "sync.failed").unwrap()
        }
        j.push(Level::Info, "ui.route").unwrap();
        j.push(Level::Error, "sensitive message").unwrap();
        j.push(Level::Error, "application.panic").unwrap();
        drop(j);
        let mut j = open();
        assert_eq!(j.entries(0).unwrap().len(), 100);
        assert_eq!(j.entries(110).unwrap()[0].event, "application.panic");
        j.db.execute(
            "INSERT INTO events(stamp,level,event) VALUES(1,'error','https://private.invalid')",
            [],
        )
        .unwrap();
        assert!(j.entries(111).unwrap().is_empty());
        j.clear().unwrap();
        assert!(open().entries(0).unwrap().is_empty());
    }
}
