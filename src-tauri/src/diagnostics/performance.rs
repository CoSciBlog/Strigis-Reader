use super::journal::{enabled, now};
use rusqlite::trace::{TraceEvent, TraceEventCodes};
use serde::Serialize;
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, VecDeque},
    sync::{Mutex, OnceLock},
    time::{Duration, Instant},
};

#[derive(Default, Serialize)]
struct Metrics {
    last: BTreeMap<&'static str, f64>,
    tasks: BTreeMap<&'static str, u32>,
    slow: VecDeque<Value>,
    queries: u64,
    peak: f64,
}
static METRICS: Mutex<Metrics> = Mutex::new(Metrics {
    last: BTreeMap::new(),
    tasks: BTreeMap::new(),
    slow: VecDeque::new(),
    queries: 0,
    peak: 0.,
});
static START: OnceLock<Instant> = OnceLock::new();
pub fn start() {
    let _ = START.set(Instant::now());
}
pub fn ready() {
    if let Some(t) = START.get()
        && let Ok(mut m) = METRICS.lock()
    {
        m.last.entry("startup").or_insert_with(|| ms(t.elapsed()));
    }
}
pub(super) fn clear() {
    if let Ok(mut m) = METRICS.lock() {
        *m = Metrics::default()
    }
}
fn ms(d: Duration) -> f64 {
    d.as_secs_f64() * 1000.
}
pub struct Timer {
    key: &'static str,
    start: Instant,
}
pub fn time(key: &'static str) -> Option<Timer> {
    if !enabled() {
        return None;
    }
    *METRICS.lock().ok()?.tasks.entry(key).or_default() += 1;
    Some(Timer {
        key,
        start: Instant::now(),
    })
}
impl Drop for Timer {
    fn drop(&mut self) {
        if let Ok(mut m) = METRICS.lock()
            && let Some(n) = m.tasks.get_mut(self.key)
        {
            *n = n.saturating_sub(1);
            if *n == 0 {
                m.tasks.remove(self.key);
            }
            m.last.insert(self.key, ms(self.start.elapsed()));
        }
    }
}
fn kind(sql: &str) -> &'static str {
    if sql.contains("FROM books b JOIN files f ON f.id=b.preferred") {
        return "catalog";
    }
    if sql.contains("cloud_queue") {
        return "queue";
    }
    match sql
        .split_ascii_whitespace()
        .next()
        .unwrap_or("")
        .to_ascii_uppercase()
        .as_str()
    {
        "SELECT" | "WITH" => "read",
        "DELETE" | "INSERT" | "REPLACE" | "UPDATE" => "write",
        "PRAGMA" => "maintenance",
        _ => "other",
    }
}
pub fn attach(db: &mut rusqlite::Connection) {
    if !enabled() {
        return;
    }
    let result = db.trace_v2(
        TraceEventCodes::SQLITE_TRACE_PROFILE,
        Some(|event: TraceEvent<'_>| {
            if let TraceEvent::Profile(stmt, d) = event
                && enabled()
                && let Ok(mut m) = METRICS.lock()
            {
                let elapsed = ms(d);
                m.queries += 1;
                m.peak = m.peak.max(elapsed);
                m.last.insert("query", elapsed);
                if elapsed >= 50. {
                    // Classify only the SQL template. Never serialize SQL or bind values.
                    m.slow
                        .push_front(json!({"at":now(),"kind":kind(&stmt.sql()),"ms":elapsed}));
                    m.slow.truncate(20);
                    drop(m);
                    super::journal::capture("debug", "database.slow");
                }
            }
        }),
    );
    if result.is_err() {
        super::journal::capture("warn", "database.failed")
    }
}

#[cfg(windows)]
fn memory() -> Option<usize> {
    use windows::Win32::System::{
        ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS},
        Threading::GetCurrentProcess,
    };
    let mut m = PROCESS_MEMORY_COUNTERS::default();
    let size = std::mem::size_of_val(&m) as u32;
    // The pseudo-handle refers to this process and m owns the full output buffer.
    unsafe { GetProcessMemoryInfo(GetCurrentProcess(), &mut m, size) }.ok()?;
    Some(m.WorkingSetSize)
}
#[cfg(target_os = "android")]
fn memory() -> Option<usize> {
    let s = std::fs::read_to_string("/proc/self/status").ok()?;
    let row = s.lines().find(|line| line.starts_with("VmRSS:"))?;
    row.split_whitespace()
        .nth(1)?
        .parse::<usize>()
        .ok()?
        .checked_mul(1024)
}
#[cfg(not(any(windows, target_os = "android")))]
fn memory() -> Option<usize> {
    None
}

pub(super) fn snapshot() -> Value {
    let mut data = METRICS
        .lock()
        .map(|m| json!(&*m))
        .unwrap_or_else(|_| json!({}));
    data["memory"] = json!(memory());
    data
}
#[test]
fn classification_discards_sql_and_parameters() {
    assert_eq!(kind("SELECT * FROM books WHERE id='sensitive'"), "read");
    assert_eq!(kind("DELETE FROM cloud_queue WHERE profile=?"), "queue");
    assert_eq!(kind("/*private*/"), "other");
    #[cfg(windows)]
    assert!(memory().is_some_and(|n| n > 0));
}
