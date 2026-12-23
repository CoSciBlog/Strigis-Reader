//! Device-local transfer settings. Never move a folder grant or cache policy via sync.
use super::{Failure, Result, Storage};
use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    path::Path,
    time::{Duration, Instant},
};

const MIB: u64 = 1 << 20;
#[derive(Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Policy {
    pub parallel: usize,
    pub retries: u8,
    wifi: bool,
    reserve: u64,
    pub days: u32,
    interval: u32,
    ahead: u8,
    pub limits: BTreeMap<String, u64>,
}
impl Default for Policy {
    fn default() -> Self {
        Self {
            parallel: 1,
            retries: 2,
            wifi: false,
            reserve: 0,
            days: 0,
            interval: 0,
            ahead: 0,
            limits: BTreeMap::new(),
        }
    }
}
impl Policy {
    fn validate(&self) -> Result<()> {
        if !(1..=4).contains(&self.parallel)
            || self.retries > 5
            || self.reserve > 1_048_576
            || self.days > 3650
            || self.interval > 10080
            || !matches!(self.ahead, 0 | 2 | 3)
            || self.limits.values().any(|v| *v > 1_048_576)
        {
            return Err(Failure("invalid"));
        }
        Ok(())
    }
    pub fn read(db: &Connection) -> Result<Self> {
        let data: String =
            db.query_row("SELECT settings FROM offline_policy WHERE id=1", [], |r| {
                r.get(0)
            })?;
        let p: Self = serde_json::from_str(&data).map_err(|_| Failure("database"))?;
        p.validate()?;
        Ok(p)
    }
    pub fn save(&self, db: &Connection) -> Result<()> {
        self.validate()?;
        db.execute(
            "UPDATE offline_policy SET settings=? WHERE id=1",
            [json!(self).to_string()],
        )?;
        Ok(())
    }
    pub fn limit(&self, library: &str) -> u64 {
        self.limits.get(library).copied().unwrap_or(0) * MIB
    }
    pub fn quota(&self, db: &Connection, library: &str, additional: u64) -> Result<()> {
        let limit = self.limit(library);
        if limit > 0 && usage(db, library)?.saturating_add(additional) > limit {
            return Err(Failure("cacheFull"));
        }
        Ok(())
    }
    pub fn check(&self, storage: &dyn Storage, dir: &Path, additional: u64) -> Result<()> {
        if self.wifi && storage.network() != "wifi" {
            return Err(Failure("wifiOnly"));
        }
        if self.reserve != 0
            && storage.free_bytes(dir)? < (self.reserve * MIB).saturating_add(additional)
        {
            return Err(Failure("freeSpace"));
        }
        Ok(())
    }
    pub fn monitor<'a>(
        &'a self,
        storage: &'a dyn Storage,
        dir: &'a Path,
    ) -> impl FnMut(u64) -> Result<()> + 'a {
        let mut last = None;
        let mut volume = 0;
        move |n| {
            volume += n;
            if volume >= MIB || last.is_none_or(|t: Instant| t.elapsed() >= Duration::from_secs(1))
            {
                self.check(storage, dir, MIB)?;
                volume = 0;
                last = Some(Instant::now());
            }
            Ok(())
        }
    }
}

pub fn usage(db: &Connection, library: &str) -> Result<u64> {
    Ok(db.query_row("SELECT coalesce(sum(r.size),0) FROM file_references r JOIN files f ON f.id=r.file WHERE f.library=? AND r.locator GLOB 'cache:*' AND r.missing=0",[library],|r|r.get::<_,i64>(0))?.max(0) as u64)
}
pub fn state(db: &Connection, storage: &dyn Storage) -> Result<Value> {
    let pins=db.prepare("SELECT p.source,p.folder,s.library,s.label FROM offline_folders p JOIN sources s ON s.id=p.source ORDER BY s.label,p.folder")?
    .query_map([],|r|Ok(json!({"source":r.get::<_,String>(0)?,"folder":r.get::<_,String>(1)?,"library":r.get::<_,String>(2)?,"name":r.get::<_,String>(3)?})))?.collect::<rusqlite::Result<Vec<_>>>()?;
    let used=db.prepare("SELECT f.library,sum(r.size) FROM file_references r JOIN files f ON f.id=r.file WHERE r.locator GLOB 'cache:*' AND r.missing=0 GROUP BY f.library")?
    .query_map([],|r|Ok((r.get::<_,String>(0)?,r.get::<_,i64>(1)?)))?.collect::<rusqlite::Result<BTreeMap<_,_>>>()?;
    Ok(json!({"pins":pins,"used":used,"network":storage.network(),"policy":Policy::read(db)?}))
}
pub fn pin(db: &Connection, source: &str, folder: &str, enabled: bool) -> Result<()> {
    if folder.len() > 16384 || (!folder.is_empty() && !folder.ends_with('/')) {
        return Err(Failure("invalid"));
    }
    if enabled {
        db.execute(
            "INSERT OR IGNORE INTO offline_folders VALUES(?,?)",
            params![source, folder],
        )?;
    } else {
        db.execute(
            "DELETE FROM offline_folders WHERE source=? AND folder=?",
            params![source, folder],
        )?;
    }
    Ok(())
}
pub fn pinned_files(db: &Connection) -> Result<Value> {
    let list=db.prepare("SELECT f.library,e.book,f.id,f.size FROM file_references r
        JOIN files f ON f.id=r.file JOIN editions e ON e.id=f.edition
        WHERE r.locator GLOB 'remote:*' AND r.missing=0
        AND EXISTS(SELECT 1 FROM offline_folders p WHERE p.source=r.source AND substr(r.folder,1,length(p.folder))=p.folder)
        AND NOT EXISTS(SELECT 1 FROM file_references c WHERE c.file=r.file AND c.missing=0 AND c.locator NOT GLOB 'remote:*' AND c.locator NOT GLOB 'network:*')
        ORDER BY f.library,r.source,r.folder")?
        .query_map([],|r|Ok(json!({"library":r.get::<_,String>(0)?,"book":r.get::<_,String>(1)?,"file":r.get::<_,String>(2)?,"size":r.get::<_,i64>(3)?})))?.collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(json!(list))
}
