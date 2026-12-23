//! Local calendar-day files. Only allowlisted codes cross either boundary.
use super::{Connection, Entry, Level, subsystem};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

#[derive(Default)]
pub(super) struct Daily {
    dir: Option<PathBuf>,
    last_day: String,
}

fn valid(day: &str) -> bool {
    day.len() == 10
        && day.bytes().enumerate().all(|(i, b)| {
            if i == 4 || i == 7 {
                b == b'-'
            } else {
                b.is_ascii_digit()
            }
        })
}

impl Daily {
    pub fn new(db: &Connection) -> Self {
        Self {
            dir: db
                .path()
                .filter(|s| !s.is_empty())
                .and_then(|s| Path::new(s).parent())
                .map(|p| p.join("diagnostic-logs")),
            ..Self::default()
        }
    }

    fn directory(&self) -> io::Result<&Path> {
        let dir = self.dir.as_deref().ok_or(io::ErrorKind::NotFound)?;
        fs::create_dir_all(dir)?;
        if !fs::symlink_metadata(dir)?.is_dir() {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        Ok(dir)
    }

    fn path(&self, day: &str) -> io::Result<PathBuf> {
        if !valid(day) {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        let path = self.directory()?.join(format!("{day}.log"));
        match fs::symlink_metadata(&path) {
            Ok(m) if !m.is_file() => Err(io::ErrorKind::PermissionDenied.into()),
            Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
            _ => Ok(path),
        }
    }

    pub fn list(&self) -> io::Result<Vec<String>> {
        let mut days = Vec::new();
        if self.dir.is_none() {
            return Ok(days);
        }
        for item in fs::read_dir(self.directory()?)? {
            let item = item?;
            if item.file_type()?.is_file()
                && let Some(day) = item
                    .file_name()
                    .to_str()
                    .and_then(|s| s.strip_suffix(".log"))
                && valid(day)
            {
                days.push(day.to_owned());
            }
        }
        days.sort_unstable_by(|a, b| b.cmp(a));
        Ok(days)
    }

    pub fn remove(&self, cutoff: Option<&str>) -> io::Result<()> {
        for day in self.list()? {
            if cutoff.is_none_or(|first| day.as_str() < first) {
                fs::remove_file(self.path(&day)?)?;
            }
        }
        Ok(())
    }

    pub fn rotate(&mut self, db: &Connection, at: i64, days: u32, force: bool) -> io::Result<()> {
        let day: String = db
            .prepare_cached("SELECT date(?/1000,'unixepoch','localtime')")
            .and_then(|mut s| s.query_row([at], |r| r.get(0)))
            .map_err(io::Error::other)?;
        if force || day != self.last_day {
            if days > 0 {
                let cutoff: String = db
                    .query_row(
                        "SELECT date(?1,printf('-%d days',?2))",
                        (&day, days - 1),
                        |r| r.get(0),
                    )
                    .map_err(io::Error::other)?;
                self.remove(Some(&cutoff))?;
            }
            self.last_day = day;
        }
        Ok(())
    }

    pub fn append(
        &mut self,
        db: &Connection,
        at: i64,
        level: Level,
        event: &str,
        days: u32,
    ) -> io::Result<()> {
        if self.dir.is_none() {
            return Ok(());
        }
        self.rotate(db, at, days, false)?;
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(self.path(&self.last_day)?)?;
        file.write_all(format!("{at} {} {event}\n", level.code()).as_bytes())
    }

    // Read one bounded page backwards. The cursor is a byte offset at a line boundary.
    pub fn page(&self, day: &str, before: Option<u64>) -> io::Result<serde_json::Value> {
        let mut file = File::open(self.path(day)?)?;
        let size = file.metadata()?.len();
        let end = before.unwrap_or(size).min(size);
        let start = end.saturating_sub(8192);
        file.seek(SeekFrom::Start(start))?;
        let mut bytes = vec![0; (end - start) as usize];
        file.read_exact(&mut bytes)?;
        let skip = if start == 0 {
            0
        } else {
            bytes.iter().position(|b| *b == b'\n').map_or(0, |p| p + 1)
        };
        let cursor = start + skip as u64;
        let entries: Vec<_> = String::from_utf8_lossy(&bytes[skip..])
            .lines()
            .rev()
            .filter_map(|line| {
                let mut fields = line.split(' ');
                let at: i64 = fields.next()?.parse().ok()?;
                let level = Level::parse(fields.next()?)?;
                let event = fields.next()?;
                if fields.next().is_some() || !(0..=253402300799999).contains(&at) {
                    return None;
                }
                Some(Entry {
                    id: at,
                    at,
                    level,
                    subsystem: subsystem(event)?,
                    event: event.to_string(),
                })
            })
            .collect();
        Ok(
            serde_json::json!({"entries": entries, "before": (cursor>0 && cursor<end).then_some(cursor)}),
        )
    }
}
