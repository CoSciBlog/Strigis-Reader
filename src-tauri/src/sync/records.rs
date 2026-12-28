use super::{
    protocol::{Identity, Record, Records, State, category},
    *,
};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Serialize, Clone, PartialEq)]
pub struct File {
    pub id: String,
    pub book: String,
    pub identity: Identity,
    pub title: String,
    pub location: String,
    #[serde(skip)]
    pub stored: String,
    pub preferred: bool,
    #[serde(skip)]
    pub hint: Option<book_index::Hint>,
    #[serde(skip)]
    pub manual: bool,
}
pub struct Local {
    pub device: String,
    pub rows: Records,
    pub enabled: BTreeSet<String>,
    pub files: BTreeMap<String, File>,
    pub app_wide: bool,
    pub ambiguous: BTreeSet<String>,
}
fn hint(raw: String) -> String {
    if raw.is_empty() {
        raw
    } else {
        hash(raw.to_lowercase().trim().as_bytes())
    }
}
pub fn files(db: &Connection, p: &Profile) -> Result<BTreeMap<String, File>> {
    let mut statement = db.prepare("SELECT f.id,b.id,f.fingerprint,f.format,f.work_key,e.identifier,coalesce(json_extract(coalesce(m.overrides,f.metadata),'$.title'),''),b.preferred=f.id,r.name,r.folder,f.size,
      (SELECT name FROM libraries WHERE id=b.library) || ' · ' || coalesce((SELECT label FROM sources WHERE id=r.source) || ' / ' || r.folder || r.name, substr(f.fingerprint,1,12))
      FROM files f JOIN editions e ON e.id=f.edition JOIN books b ON b.id=e.book LEFT JOIN metadata m ON m.book=b.id
      LEFT JOIN file_references r ON r.rowid=(SELECT x.rowid FROM file_references x WHERE x.file=f.id AND x.missing=0 AND x.locator NOT LIKE 'cache:%'
          ORDER BY x.locator LIKE 'remote:%' DESC,x.folder,x.name LIMIT 1)
      WHERE (?1='*' OR b.library=?1) AND f.library=b.library AND (length(f.fingerprint)=64 OR
        (?1='*' AND f.fingerprint LIKE 'pending:%' AND r.locator LIKE 'remote:%'))").db()?;
    statement
        .query_map([&p.library], |r| {
            let id: String = r.get(0)?;
            let stored: String = r.get(2)?;
            let listing = if p.library == APP_SCOPE
                && let Some(name) = r.get::<_, Option<String>>(8)?
            {
                book_index::Hint::new(name, r.get(9)?, r.get(10)?, &stored)
            } else {
                None
            };
            let identity = Identity {
                fingerprint: stored.clone(),
                format: r.get(3)?,
                work: hint(r.get(4)?),
                identifier: hint(r.get(5)?),
            };
            Ok((
                id.clone(),
                File {
                    id,
                    book: r.get(1)?,
                    stored,
                    identity,
                    title: r.get(6)?,
                    preferred: r.get(7)?,
                    hint: listing,
                    manual: false,
                    location: r.get(11)?,
                },
            ))
        })
        .db()?
        .collect::<rusqlite::Result<_>>()
        .db()
}

const PROGRESS:&str="SELECT coalesce(p.file,b.preferred),'',p.updated,
 json_object('status',p.status,'anchor',json(p.locator),'adapter',p.adapter,'section',p.section,
 'fraction',p.fraction,'lastRead',p.last_read,'started',p.started,'completed',p.completed,
 'furthest',p.furthest,'best',json(p.best_locator),'bestFile',f.fingerprint)
 FROM reading_progress p JOIN books b ON p.book=b.id LEFT JOIN files f ON p.best_file=f.id WHERE (?1='*' OR b.library=?1)";
const MARKS:&str="SELECT a.file,a.id,a.updated,json_object('kind',kind,'anchor',json(locator),'quote',quote,
 'body',body,'title',title,'color',color) FROM annotations a JOIN books b ON a.book=b.id WHERE (?1='*' OR b.library=?1)";
const SESSIONS:&str="SELECT s.file,s.id,s.updated,json_object('started',started,'ended',ended,'active',active,'mode',mode,
 'state',state,'initial',json(initial),'final',json(final),'words',words,'pages',pages,'device',device)
 FROM reading_sessions s JOIN books b ON s.book=b.id WHERE (?1='*' OR b.library=?1) AND s.state!='active'";
const MEMBERS:&str="SELECT b.preferred,'',0,json_group_array(c.name ORDER BY c.name)
 FROM members m JOIN books b ON m.book=b.id JOIN collections c ON c.id=m.collection WHERE (?1='*' OR b.library=?1) AND c.library=b.library GROUP BY b.id";
const FAVORITES: &str = "SELECT b.preferred,'',0,'true' FROM favorites f JOIN books b ON b.id=f.book WHERE (?1='*' OR b.library=?1)";
const META: &str = "SELECT b.preferred,'',0,m.overrides FROM metadata m JOIN books b ON b.id=m.book WHERE (?1='*' OR b.library=?1)";
const SAMPLES: &str =
    "SELECT s.file,s.id,0,json_object('category',s.category,'data',json(s.payload))
 FROM cloud_samples s JOIN books b ON s.book=b.id WHERE (?1='*' OR b.library=?1)";

impl Local {
    pub fn matches(&self, b: &Identity) -> bool {
        self.files
            .get(&b.fingerprint)
            .is_some_and(|f| f.identity.format == b.format)
    }
    fn push(&mut self, kind: &str, id: &str, book: Option<Identity>, data: Value, modified: i64) {
        if !self.enabled.contains(kind) {
            return;
        }
        let key = format!("{kind}:{id}");
        self.rows.insert(
            key,
            Record {
                book,
                data,
                device: self.device.clone(),
                rev: 1,
                modified: if modified > 0 { modified } else { now() },
            },
        );
    }
    pub fn read(db: &Connection, p: &Profile, state: &State, portable: &Value) -> Result<Self> {
        let mut files = files(db, p)?;
        for (remote, id) in &state.links {
            if let Some(f) = files.get_mut(id) {
                f.identity.fingerprint = remote.clone();
                f.manual = true;
            }
        }
        // One remote fingerprint cannot safely address independent copies in two libraries.
        // Leave those records untouched, including their acknowledged tombstone state.
        let app_wide = p.library == APP_SCOPE;
        let mut duplicates = BTreeSet::new();
        if app_wide {
            book_index::bind(&mut files, &state.books, &mut duplicates);
            let mut seen = BTreeSet::new();
            for f in files.values() {
                if !seen.insert(&f.identity.fingerprint) {
                    duplicates.insert(f.identity.fingerprint.clone());
                }
            }
            files.retain(|_, f| !duplicates.contains(&f.identity.fingerprint));
        }
        let aliases: BTreeMap<_, _> = files
            .values()
            .filter(|f| f.stored != f.identity.fingerprint)
            .map(|f| (f.stored.as_str(), &f.identity.fingerprint))
            .collect();
        let mut enabled = p.categories.clone();
        if portable.is_null() {
            for k in ["profiles", "settings", "appearance"] {
                enabled.remove(k);
            }
        }
        let mut local = Self {
            enabled,
            app_wide,
            ambiguous: duplicates,
            device: db
                .query_row("SELECT device FROM reading_device", [], |r| r.get(0))
                .db()?,
            rows: Records::new(),
            files: files
                .values()
                .map(|f| (f.identity.fingerprint.clone(), f.clone()))
                .collect(),
        };
        require(local.files.len() == files.len(), "edition")?;
        // A format switch must not look like deletion and recreation of book-level data.
        let mut bindings = BTreeMap::new();
        for (key, base) in &state.base {
            if !base.deleted
                && matches!(
                    category(key),
                    "profiles" | "metadata" | "collections" | "favorites"
                )
                && let Some(f) = base
                    .book
                    .as_ref()
                    .and_then(|b| local.files.get(&b.fingerprint))
            {
                bindings
                    .entry(category(key))
                    .or_insert_with(BTreeMap::new)
                    .insert(f.book.clone(), f.identity.clone());
            }
        }
        let identity = |kind: &str, f: &File| {
            bindings
                .get(kind)
                .and_then(|v| v.get(&f.book))
                .cloned()
                .unwrap_or_else(|| f.identity.clone())
        };
        for k in ["profiles", "settings", "appearance"] {
            if !portable[k].is_null() {
                local.push(k, "global", None, portable[k].clone(), 0);
            }
        }
        if let Some(layers) = portable["books"].as_object() {
            for f in files.values().filter(|f| f.preferred) {
                if let Some(layer) = layers.get(&f.book) {
                    let book = identity("profiles", f);
                    local.push(
                        "profiles",
                        &book.fingerprint,
                        Some(book.clone()),
                        layer.clone(),
                        0,
                    )
                }
            }
        }
        let goal: u32 = db
            .query_row("SELECT goal FROM reading_device", [], |r| r.get(0))
            .db()?;
        local.push("goals", "global", None, json!(goal), 0);
        if !app_wide && local.enabled.contains("collections") {
            let names: String = db
                .query_row(
                    "SELECT json_group_array(name ORDER BY name) FROM collections WHERE library=?",
                    [&p.library],
                    |r| r.get(0),
                )
                .db()?;
            local.push("collections", "global", None, parse(&names)?, 0);
        }
        for (kind, sql) in [
            ("samples", SAMPLES),
            ("progress", PROGRESS),
            ("marks", MARKS),
            ("sessions", SESSIONS),
            ("favorites", FAVORITES),
            ("collections", MEMBERS),
            ("metadata", META),
        ] {
            let enabled = match kind {
                "samples" | "sessions" => ["sessions", "statistics", "history"]
                    .iter()
                    .any(|k| local.enabled.contains(*k)),
                "marks" => ["bookmarks", "highlights", "notes"]
                    .iter()
                    .any(|k| local.enabled.contains(*k)),
                _ => local.enabled.contains(kind),
            };
            if !enabled {
                continue;
            }
            let mut stmt = db.prepare(sql).db()?;
            let mut cursor = stmt.query([&p.library]).db()?;
            while let Some(row) = cursor.next().db()? {
                let Some(file) = row
                    .get::<_, Option<String>>(0)
                    .db()?
                    .and_then(|k| files.get(&k))
                else {
                    continue;
                };
                let identity = identity(kind, file);
                let id: String = row.get(1).db()?;
                let id = if id.is_empty() {
                    &identity.fingerprint
                } else {
                    &id
                };
                let stamp = row.get(2).db()?;
                let mut data: Value = parse(&row.get::<_, String>(3).db()?)?;
                if kind == "progress"
                    && let Some(best) = data["bestFile"].as_str()
                    && let Some(remote) = aliases.get(best)
                {
                    data["bestFile"] = json!(remote);
                }
                let book = Some(identity.clone());
                match kind {
                    "marks" => local.push(mark_kind(&data)?, id, book, data, stamp),
                    "samples" => local.push(
                        data["category"].as_str().ok_or("invalid")?,
                        id,
                        book,
                        data["data"].clone(),
                        stamp,
                    ),
                    "sessions" => {
                        let mut timing = json!({"started":data["started"],"ended":data["ended"],"active":data["active"],"mode":data["mode"],"state":data["state"]});
                        local.push("history", id, book.clone(), timing.clone(), stamp);
                        timing["words"] = data["words"].clone();
                        timing["pages"] = data["pages"].clone();
                        local.push("statistics", id, book.clone(), timing, stamp);
                        local.push(kind, id, book, data, stamp)
                    }
                    _ => local.push(kind, id, book, data, stamp),
                }
            }
        }
        // Only a previously acknowledged live record can become a local tombstone.
        for (key, base) in &state.base {
            if !base.deleted
                && !(app_wide && key == "collections:global")
                && local.enabled.contains(category(key))
                && !local.rows.contains_key(key)
                && base.book.as_ref().is_none_or(|b| local.matches(b))
            {
                local.rows.insert(
                    key.clone(),
                    Record {
                        rev: 1,
                        device: local.device.clone(),
                        modified: now(),
                        book: base.book.clone(),
                        data: Value::Null,
                    },
                );
            }
        }
        Ok(local)
    }
    pub fn changes(&self, state: &State) -> BTreeMap<String, String> {
        self.rows
            .iter()
            .filter_map(|(k, r)| {
                let digest = r.digest();
                state
                    .base
                    .get(k)
                    .is_none_or(|v| v.digest != digest)
                    .then(|| (k.clone(), digest))
            })
            .collect()
    }
    pub fn same(&self, other: &Self) -> bool {
        self.files == other.files
            && self.rows.len() == other.rows.len()
            && self.rows.iter().all(|(k, r)| {
                other
                    .rows
                    .get(k)
                    .is_some_and(|o| o.data == r.data && o.book == r.book)
            })
    }
}
fn mark_kind(data: &Value) -> Result<&'static str> {
    match data["kind"].as_str() {
        Some("bookmark") => Ok("bookmarks"),
        Some("highlight") => Ok("highlights"),
        Some("annotation" | "note") => Ok("notes"),
        _ => Err("invalid"),
    }
}
fn anchor(value: &Value) -> bool {
    serde_json::from_value::<crate::reader::Anchor>(value.clone())
        .is_ok_and(|a| a.key.len() <= 2048 && (0.0..=1.0).contains(&a.ratio))
}
pub(super) fn digest(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|v| v.is_ascii_hexdigit())
}
fn text(v: &Value, max: usize) -> bool {
    v.as_str().is_some_and(|s| s.chars().count() <= max)
}
pub fn validate(key: &str, row: &Record) -> Result<()> {
    let (kind, id) = key.split_once(':').ok_or("invalid")?;
    require(
        CATEGORIES.contains(&kind)
            && row.rev > 0
            && row.rev < i64::MAX as u64
            && row.modified > 0
            && row.device.len() == 32
            && row.device.bytes().all(|v| v.is_ascii_hexdigit()),
        "invalid",
    )?;
    if let Some(b) = &row.book {
        require(
            digest(&b.fingerprint)
                && matches!(
                    b.format.as_str(),
                    "EPUB" | "PDF" | "CBZ" | "TXT" | "FB2" | "AZW3" | "MOBI"
                )
                && [b.work.as_str(), b.identifier.as_str()]
                    .iter()
                    .all(|s| s.is_empty() || digest(s)),
            "invalid",
        )?;
        require(
            match kind {
                "history" | "statistics" | "sessions" | "bookmarks" | "highlights" | "notes" => {
                    uuid::Uuid::parse_str(id).is_ok()
                }
                "goals" | "settings" | "appearance" => false,
                _ => id == b.fingerprint,
            },
            "invalid",
        )?;
    } else {
        require(
            id == "global"
                && matches!(
                    kind,
                    "profiles" | "settings" | "appearance" | "goals" | "collections"
                ),
            "invalid",
        )?
    }
    let d = &row.data;
    if d.is_null() {
        return Ok(());
    }
    require(d.to_string().len() <= 512 * 1024, "limit")?;
    let time = |k: &str| {
        d[k].as_i64()
            .is_some_and(|v| (0..4_102_444_800_000).contains(&v))
    };
    let fraction = |k: &str| d[k].as_f64().is_some_and(|v| (0.0..=1.0).contains(&v));
    let valid = match kind {
        "progress" => {
            matches!(
                d["status"].as_str(),
                Some("unread" | "reading" | "rereading" | "abandoned" | "finished")
            ) && fraction("fraction")
                && fraction("furthest")
                && d["fraction"].as_f64() <= d["furthest"].as_f64()
                && (anchor(&d["anchor"]) || d["anchor"].is_null() && d["lastRead"].is_null())
                && (d["best"].is_null() || anchor(&d["best"]))
                && (d["bestFile"].is_null() || d["bestFile"].as_str().is_some_and(digest))
                && (d["section"].is_null() || d["section"].as_u64().is_some_and(|v| v < 1_000_000))
                && (d["adapter"].is_null() || text(&d["adapter"], 100))
                && ["started", "completed", "lastRead"]
                    .iter()
                    .all(|k| d[*k].is_null() || time(k))
        }
        "notes" | "bookmarks" | "highlights" => {
            mark_kind(d)? == kind
                && anchor(&d["anchor"])
                && text(&d["body"], 12000)
                && text(&d["title"], 180)
                && text(&d["quote"], 4096)
                && matches!(d["color"].as_str(), Some("gold" | "mint" | "sky" | "rose"))
        }
        "sessions" | "statistics" | "history" => {
            time("started")
                && time("ended")
                && d["active"].as_u64().is_some_and(|v| {
                    v <= u32::MAX as u64
                        && d["started"].as_i64().unwrap() + v as i64 == d["ended"].as_i64().unwrap()
                })
                && matches!(
                    d["mode"].as_str(),
                    Some("single" | "paged" | "spread" | "scroll" | "rapid" | "listen")
                )
                && matches!(
                    d["state"].as_str(),
                    Some("idle" | "sleep" | "background" | "closed" | "switch" | "interrupted")
                )
                && (kind == "history"
                    || ["pages", "words"]
                        .iter()
                        .all(|k| d[*k].as_u64().is_some_and(|v| v <= u32::MAX as u64)))
                && (kind != "sessions"
                    || anchor(&d["initial"]) && anchor(&d["final"]) && text(&d["device"], 32))
        }
        "metadata" => {
            serde_json::from_value::<crate::formats::Metadata>(d.clone()).is_ok_and(|m| m.valid())
        }
        "goals" => d.as_u64().is_some_and(|v| v <= 1440),
        "favorites" => d == true,
        "collections" => d.as_array().is_some_and(|a| {
            a.len() <= 5000
                && a.iter().all(|v| {
                    v.as_str()
                        .is_some_and(|s| !s.trim().is_empty() && s.len() <= 512)
                })
        }),
        "settings" => {
            matches!(d["language"].as_str(), Some("auto" | "de" | "en"))
                && matches!(d["start"].as_str(), Some("home" | "settings" | "about"))
        }
        "appearance" => {
            matches!(d["theme"].as_str(), Some("system" | "light" | "dark"))
                && matches!(d["density"].as_str(), Some("comfortable" | "compact"))
                && d["fontSize"]
                    .as_u64()
                    .is_some_and(|n| (85..=150).contains(&n) && n % 5 == 0)
                && d["accent"].as_str().is_some_and(|s| {
                    s.len() == 7
                        && s.starts_with('#')
                        && s[1..].bytes().all(|c| c.is_ascii_hexdigit())
                })
                && d["reducedMotion"].is_boolean()
                && d["highContrast"].is_boolean()
        }
        "profiles" => {
            d.is_object()
                && (row.book.is_some()
                    || (d["version"] == 1
                        && d["layers"].is_object()
                        && d["controls"].is_object()
                        && d["widgets"].is_object()
                        && d["saved"].is_array()))
        }
        _ => false,
    };
    require(valid, "invalid")
}

fn names(db: &Connection, p: &Profile, book: Option<&str>, data: &Value) -> Result<()> {
    let list = data.as_array().cloned().unwrap_or_default();
    let library = if p.library == APP_SCOPE {
        db.query_row(
            "SELECT library FROM books WHERE id=?",
            [book.ok_or("edition")?],
            |r| r.get::<_, String>(0),
        )
        .db()?
    } else {
        p.library.clone()
    };
    if let Some(book) = book {
        db.execute("DELETE FROM members WHERE book=?", [book])
            .db()?;
    } else {
        // Retain concurrently populated collections until their own memberships converge.
        db.execute("DELETE FROM collections WHERE library=? AND name NOT IN (SELECT value FROM json_each(?))
          AND NOT EXISTS(SELECT 1 FROM members WHERE collection=collections.id)",params![library,json!(list).to_string()]).db()?;
    }
    for name in list {
        db.execute(
            "INSERT OR IGNORE INTO collections VALUES(?,?,?)",
            params![crate::catalog::id(), library, name.as_str()],
        )
        .db()?;
        if let Some(book) = book {
            db.execute("INSERT OR IGNORE INTO members SELECT id,? FROM collections WHERE name=? AND library=?",params![book,name.as_str(),library]).db()?;
        }
    }
    Ok(())
}
pub fn apply(db: &Connection, p: &Profile, local: &Local, changes: &Records) -> Result<Value> {
    let mut portable = json!({"books":{}});
    for (key, row) in changes {
        validate(key, row)?;
        let (kind, id) = key.split_once(':').ok_or("invalid")?;
        let d = &row.data;
        let deleted = d.is_null();
        let file = row
            .book
            .as_ref()
            .and_then(|b| local.files.get(&b.fingerprint));
        if row.book.is_some() {
            require(file.is_some(), "edition")?
        }
        match kind {
            "goals" => {
                db.execute(
                    "UPDATE reading_device SET goal=?",
                    [d.as_i64().unwrap_or(0)],
                )
                .db()?;
                continue;
            }
            "settings" | "appearance" | "profiles" => {
                if let Some(file) = file {
                    portable["books"][&file.book] = d.clone()
                } else {
                    portable[kind] = d.clone()
                }
                continue;
            }
            "collections" => {
                names(db, p, file.map(|f| f.book.as_str()), d)?;
                continue;
            }
            _ => (),
        }
        let f = file.ok_or("edition")?;
        let b = &f.book;
        let val = |k: &str| d[k].as_str();
        let num = |k: &str| d[k].as_i64();
        match kind {
            "progress" => {
                require(!db.query_row("SELECT EXISTS(SELECT 1 FROM reading_sessions WHERE book=? AND state='active')",[b],|r|r.get::<_,bool>(0)).db()?,"changed")?;
                if deleted {
                    db.execute(
                        "DELETE FROM reading_progress WHERE book=? AND (file=? OR file IS NULL)",
                        params![b, f.id],
                    )
                    .db()?;
                } else {
                    let best = val("bestFile")
                        .and_then(|fp| local.files.get(fp))
                        .filter(|other| other.book == *b);
                    let best_file = best.map(|f| &f.id);
                    db.execute("INSERT INTO reading_progress(book,file,edition,locator,fraction,updated,adapter,section,last_read,started,completed,status,furthest,best_locator,best_file,device,revision)
                      SELECT ?1,f.id,f.edition,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16 FROM files f WHERE f.id=?2
                      ON CONFLICT(book) DO UPDATE SET file=excluded.file,edition=excluded.edition,locator=excluded.locator,
                      fraction=excluded.fraction,updated=excluded.updated,adapter=excluded.adapter,section=excluded.section,
                      last_read=excluded.last_read,started=excluded.started,completed=excluded.completed,status=excluded.status,
                      furthest=excluded.furthest,best_locator=excluded.best_locator,best_file=excluded.best_file,
                      device=excluded.device,revision=max(revision+1,excluded.revision)",
                      params![b,f.id,d["anchor"].to_string(),d["fraction"].as_f64(),row.modified,val("adapter"),num("section"),num("lastRead"),
                      num("started"),num("completed"),val("status"),d["furthest"].as_f64(),d["best"].to_string(),best_file,row.device,row.rev as i64]).db()?;
                }
            }
            "metadata" => {
                if deleted {
                    db.execute("DELETE FROM metadata WHERE book=?", [b]).db()?;
                } else {
                    db.execute(
                        "INSERT OR REPLACE INTO metadata VALUES(?,?)",
                        params![b, d.to_string()],
                    )
                    .db()?;
                }
                crate::catalog::index(db, b).map_err(|_| "database")?;
            }
            "favorites" => {
                if deleted {
                    db.execute("DELETE FROM favorites WHERE book=?", [b]).db()?;
                } else {
                    db.execute("INSERT OR IGNORE INTO favorites VALUES(?)", [b])
                        .db()?;
                }
            }
            "notes" | "highlights" | "bookmarks" => {
                let allowed = match kind {
                    "notes" => "kind IN ('note','annotation')",
                    "bookmarks" => "kind='bookmark'",
                    _ => "kind='highlight'",
                };
                let collision:bool=db.query_row(&format!("SELECT EXISTS(SELECT 1 FROM annotations WHERE id=? AND NOT (book=? AND file=? AND {allowed}))"),
                    params![id,b,f.id],|r|r.get(0)).db()?;
                require(!collision, "edition")?;
                if deleted {
                    db.execute(
                        "DELETE FROM annotations WHERE id=? AND book=?",
                        params![id, b],
                    )
                    .db()?;
                } else {
                    db.execute("INSERT INTO annotations (id,book,file,kind,locator,title,body,quote,color,updated,device,revision)
                      VALUES(?,?,?,?,?,?,?,?,?,?,?,?) ON CONFLICT(id) DO UPDATE SET
                      locator=excluded.locator,kind=excluded.kind,body=excluded.body,title=excluded.title,quote=excluded.quote,color=excluded.color,
                      updated=excluded.updated,device=excluded.device,revision=max(revision+1,excluded.revision)",
                      params![id,b,f.id,val("kind"),d["anchor"].to_string(),val("title"),val("body"),val("quote"),val("color"),row.modified,row.device,row.rev as i64]).db()?;
                }
            }
            "sessions" => {
                if deleted {
                    db.execute(
                        "DELETE FROM reading_sessions WHERE id=? AND book=? AND state!='active'",
                        params![id, b],
                    )
                    .db()?;
                } else {
                    require(db.execute("INSERT INTO reading_sessions(id,book,file,started,ended,active,initial,final,mode,state,device,revision,updated,words,pages)
                       VALUES(?,?,?,?,?,?,?,?,?,?,?,?,?,?,?) ON CONFLICT(id) DO UPDATE SET started=excluded.started,ended=excluded.ended,
                       active=excluded.active,initial=excluded.initial,final=excluded.final,mode=excluded.mode,state=excluded.state,updated=excluded.updated,
                       words=excluded.words,pages=excluded.pages,revision=max(revision+1,excluded.revision)
                       WHERE book=excluded.book AND file=excluded.file AND device=excluded.device AND state!='active'",
                       params![id,b,f.id,num("started"),num("ended"),num("active"),d["initial"].to_string(),d["final"].to_string(),val("mode"),val("state"),val("device"),row.rev as i64,row.modified,num("words"),num("pages")]).db()?==1,"edition")?;
                }
            }
            "history" | "statistics" => {
                if deleted {
                    db.execute(
                        "DELETE FROM cloud_samples WHERE category=? AND id=? AND book=?",
                        params![kind, id, b],
                    )
                    .db()?;
                } else {
                    require(db.execute("INSERT INTO cloud_samples(id,category,book,file,payload) VALUES(?,?,?,?,?)
                      ON CONFLICT(id,category) DO UPDATE SET payload=excluded.payload WHERE book=excluded.book AND file=excluded.file",
                      params![id,kind,b,f.id,d.to_string()]).db()?==1,"edition")?;
                }
            }
            _ => return Err("invalid"),
        }
    }
    Ok(portable)
}
