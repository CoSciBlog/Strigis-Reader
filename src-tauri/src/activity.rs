use crate::{
    catalog::{Catalog, id},
    database, log,
    reader::Anchor,
};
use rusqlite::{Connection, Result, TransactionBehavior, params};
use serde::Deserialize;
use serde_json::{Value, json};
use tauri::Manager;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Checkpoint {
    id: String,
    revision: u32,
    started: i64,
    active: u32,
    mode: String,
    state: String,
    initial: Anchor,
    section: u32,
    adapter: String,
    words: u32,
    pages: u32,
}

fn valid(condition: bool) -> Result<()> {
    condition.then_some(()).ok_or(rusqlite::Error::InvalidQuery)
}

fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as i64
}

pub fn recover(db: &Connection) -> Result<()> {
    let count=db.execute("UPDATE reading_sessions SET state='interrupted',revision=revision+1,updated=? WHERE state='active'",[now()])?;
    if count > 0 {
        log("info", "sessions.recovered")
    }
    Ok(())
}

impl Checkpoint {
    pub fn persist(
        &self,
        db: &mut Connection,
        book: &str,
        file: &str,
        anchor: &Anchor,
        fraction: f64,
    ) -> Result<()> {
        let stamp = now();
        valid(
            uuid::Uuid::parse_str(&self.id).is_ok()
                && self.revision > 0
                && self.started > 0
                && self.started <= stamp + 60_000
                && self.started + i64::from(self.active) <= stamp + 60_000
                && self.initial.key.len() <= 2048
                && (0.0..=1.0).contains(&self.initial.ratio)
                && self.adapter.len() <= 100
                && matches!(
                    self.mode.as_str(),
                    "paged" | "single" | "spread" | "scroll" | "rapid" | "listen"
                )
                && matches!(
                    self.state.as_str(),
                    "active" | "idle" | "sleep" | "background" | "closed" | "switch"
                ),
        )?;
        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let device: String =
            tx.query_row("SELECT device FROM reading_device", [], |row| row.get(0))?;
        let locator = json!(anchor).to_string();
        // Each checkpoint is cumulative. Reject old revisions, closed IDs and deleted sessions
        // before touching the latest position, even on a delayed retry.
        let changed=tx.execute("INSERT INTO reading_sessions
            (id,book,file,started,ended,active,initial,final,mode,state,device,revision,updated,words,pages)
            SELECT ?1,?2,?3,?4,?4+?5,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14
            WHERE NOT EXISTS (SELECT 1 FROM reading_deletions WHERE entity='session' AND id=?1)
            ON CONFLICT(id) DO UPDATE SET ended=excluded.ended, active=excluded.active,
            final=excluded.final, state=excluded.state, revision=excluded.revision,updated=excluded.updated,
            words=excluded.words,pages=excluded.pages
            WHERE state='active' AND revision<excluded.revision AND device=excluded.device
            AND started=excluded.started AND active<=excluded.active AND book=excluded.book AND file=excluded.file",
            params![self.id,book,file,self.started,self.active,json!(self.initial).to_string(),locator,self.mode,self.state,device,self.revision,stamp,self.words,self.pages])?;
        if changed == 0 {
            return Ok(());
        }
        valid(tx.execute("INSERT INTO reading_progress
            (book,file,edition,locator,fraction,updated,last_read,started,section,adapter,device,furthest,best_locator,best_file,revision)
            SELECT ?1,?2,f.edition,?3,?4,?5,?5,?5,?6,?7,?8,?4,?3,?2,
              coalesce((SELECT revision+1 FROM reading_deletions WHERE entity='progress' AND id=?1),1)
            FROM files f JOIN editions e ON f.edition=e.id WHERE f.id=?2 AND e.book=?1
            ON CONFLICT(book) DO UPDATE SET file=excluded.file,edition=excluded.edition,
            locator=excluded.locator,fraction=excluded.fraction,updated=excluded.updated,last_read=excluded.last_read,
            started=coalesce(started,excluded.started),section=excluded.section,adapter=excluded.adapter,
            status=CASE WHEN status='unread' THEN 'reading' ELSE status END,
            device=excluded.device,revision=revision+1,
            best_file=CASE WHEN best_locator IS NULL OR excluded.fraction>furthest THEN excluded.file ELSE best_file END,
            best_locator=CASE WHEN best_locator IS NULL OR excluded.fraction>furthest THEN excluded.locator ELSE best_locator END,
            furthest=max(furthest,excluded.fraction)",
            params![book,file,locator,fraction,stamp,self.section,self.adapter,device])?==1)?;
        tx.commit()?;
        if self.state != "active" {
            log(
                "info",
                match self.state.as_str() {
                    "idle" => "session.idle",
                    "sleep" => "session.sleep",
                    "background" => "session.background",
                    _ => "session.closed",
                },
            );
        } else if self.revision == 1 {
            log("info", "session.started")
        }
        Ok(())
    }
}

#[derive(Deserialize)]
pub struct Mark {
    id: String,
    book: String,
    file: String,
    kind: String,
    anchor: Anchor,
    title: String,
    body: String,
    quote: String,
    color: String,
    revision: u32,
}

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase")]
pub enum Request {
    Snapshot,
    Metrics { book: Option<String> },
    Progress { book: String },
    Status { book: String, status: String },
    Reset { book: String },
    Marks { book: Option<String> },
    Put { mark: Mark },
    Remove { id: String, revision: u32 },
    Goal { minutes: u32 },
    Clear,
    Check,
    Event { event: String },
}

fn rows(db: &Connection, sql: &str, args: impl rusqlite::Params) -> Result<Vec<Value>> {
    db.prepare(sql)?
        .query_map(args, |r| r.get::<_, String>(0))?
        .map(|s| serde_json::from_str(&s?).map_err(|_| rusqlite::Error::InvalidQuery))
        .collect()
}

fn marks(db: &Connection, book: Option<String>) -> Result<Value> {
    Ok(Value::Array(rows(db,"SELECT json_object('id',id,'book',book,'file',file,'kind',kind,'title',title,
      'body',body,'quote',quote,'anchor',json(locator),'color',color,'device',device,'revision',revision,'updated',updated)
      FROM annotations WHERE ?1 IS NULL OR book=?1 ORDER BY updated DESC,rowid DESC",[book])?))
}

// Home and book details only need measurements, never locators or device IDs.
fn metrics(db: &Connection, book: Option<String>) -> Result<Value> {
    let sessions = rows(db, "SELECT json_object('id',id,'book',book,'started',started,'ended',ended,
        'active',active,'revision',revision,'words',words,'pages',pages)
        FROM reading_sessions WHERE started IS NOT NULL AND ended IS NOT NULL AND (?1 IS NULL OR book=?1)
        UNION ALL
        SELECT json_set(payload,'$.id',id,'$.book',book,'$.revision',0)
        FROM cloud_samples WHERE category='statistics' AND (?1 IS NULL OR book=?1)
        AND NOT EXISTS(SELECT 1 FROM reading_sessions s WHERE s.id=cloud_samples.id)", [&book])?;
    let (inventory, completed): (i64,i64) = db.query_row(
        "SELECT count(*),count(p.completed) FROM books b LEFT JOIN reading_progress p ON b.id=p.book
         WHERE b.preferred IS NOT NULL AND (?1 IS NULL OR b.id=?1)",[book],|r| Ok((r.get(0)?,r.get(1)?)))?;
    Ok(json!({"sessions":sessions,"inventory":inventory,"completed":completed}))
}

fn snapshot(db: &Connection) -> Result<Value> {
    let inventory = rows(
        db,
        "SELECT json_object('library',b.library,'name',l.name,'count',count(*),
        'unread',sum(coalesce(p.status,'unread')='unread')) FROM books b JOIN libraries l ON b.library=l.id
        LEFT JOIN reading_progress p ON p.book=b.id
        WHERE b.preferred IS NOT NULL GROUP BY b.library",
        [],
    )?;
    let books=rows(db,"SELECT json_object('id',b.id,'title',json_extract(coalesce(m.overrides,f.metadata),'$.title'),
      'author',json_extract(coalesce(m.overrides,f.metadata),'$.author'),
      'publisher',json_extract(coalesce(m.overrides,f.metadata),'$.publisher'),
      'genres',json_extract(coalesce(m.overrides,f.metadata),'$.genres'),
      'language',json_extract(coalesce(m.overrides,f.metadata),'$.language'),
      'fraction',p.fraction,
      'cover',(SELECT id FROM covers WHERE book=b.id ORDER BY manual DESC LIMIT 1),
      'library',b.library,'name',l.name,'started',p.started,'completed',p.completed,'status',coalesce(p.status,'unread'))
      FROM books b JOIN libraries l ON b.library=l.id JOIN files f ON b.preferred=f.id
      LEFT JOIN metadata m ON m.book=b.id LEFT JOIN reading_progress p ON p.book=b.id
      WHERE p.book IS NOT NULL OR EXISTS(SELECT 1 FROM reading_sessions s WHERE s.book=b.id)
      OR EXISTS(SELECT 1 FROM cloud_samples s WHERE s.book=b.id)
      OR EXISTS(SELECT 1 FROM annotations a WHERE a.book=b.id) ORDER BY 1",[])?;
    let sessions = rows(
        db,
        "SELECT json_object('id',id,'book',book,'file',file,'started',started,'ended',ended,
       'initial',json(initial),'final',json(final),'active',active,'mode',mode,'state',state,
       'words',words,'pages',pages,'revision',revision,'device',device,'updated',updated)
       FROM reading_sessions WHERE started IS NOT NULL AND ended IS NOT NULL ORDER BY started DESC",
        [],
    )?;
    let projections=rows(db,"SELECT json_set(payload,'$.id',id,'$.book',book,'$.projection',category)
        FROM cloud_samples WHERE NOT EXISTS(SELECT 1 FROM reading_sessions s WHERE s.id=cloud_samples.id)",[])?;
    let (goal, device): (u32, String) =
        db.query_row("SELECT goal,device FROM reading_device", [], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })?;
    log("info", "statistics.loaded");
    Ok(
        json!({"inventory":inventory,"books":books,"sessions":sessions,"goal":goal,"device":device,"projections":projections}),
    )
}

fn handle(db: &mut Connection, request: Request) -> Result<Value> {
    use Request::*;
    let stamp = now();
    let tx = db.transaction_with_behavior(match request {
        Snapshot | Metrics { .. } | Progress { .. } | Marks { .. } | Check | Event { .. } => {
            TransactionBehavior::Deferred
        }
        _ => TransactionBehavior::Immediate,
    })?;
    let result=match request {
        Snapshot=>snapshot(&tx)?,
        Metrics{book}=>metrics(&tx,book)?,
        Progress{book}=>rows(&tx,"SELECT json_object('status',status,'latest',fraction,'furthest',furthest,'lastRead',last_read,'revision',revision)
            FROM reading_progress WHERE book=?",[book])?.pop().unwrap_or(Value::Null),
        Status{book,status}=>{
            valid(matches!(status.as_str(),"reading"|"unread"|"finished"|"rereading"|"abandoned"))?;
            tx.execute("INSERT INTO reading_progress(book,locator,fraction,updated,status,started,completed,device,revision)
              SELECT ?1,'null',0,?2,?3,iif(?3='unread',NULL,?2),iif(?3='finished',?2,NULL),device,
              coalesce((SELECT revision+1 FROM reading_deletions WHERE entity='progress' AND id=?1),1)
              FROM reading_device WHERE 1
              ON CONFLICT(book) DO UPDATE SET status=excluded.status,updated=excluded.updated,revision=revision+1,
              device=excluded.device,started=coalesce(started,excluded.started),completed=coalesce(excluded.completed,completed)",
              params![book,stamp,status])?;
            Value::Null
        },
        Reset{book}=>{
            tx.execute("DELETE FROM reading_progress WHERE book=?",[book])?;
            Value::Null
        },
        Marks{book}=>marks(&tx,book)?,
        Put{mark:m}=>{
            valid(m.title.chars().count()<=180 && m.body.chars().count()<=12000 && m.quote.chars().count()<=4096 &&
                m.anchor.key.len()<=2048 && (0.0..=1.0).contains(&m.anchor.ratio) &&
                matches!(m.color.as_str(),"gold"|"mint"|"sky"|"rose") &&
                match m.kind.as_str() {
                    "bookmark" => m.quote.is_empty() || !m.quote.trim().is_empty(),
                    "note" => m.quote.is_empty(),
                    "highlight" | "annotation" => !m.quote.trim().is_empty(),
                    _ => false,
                } &&
                (!matches!(m.kind.as_str(),"note"|"annotation") || !m.body.trim().is_empty()))?;
            if m.id.is_empty() && m.revision==0 {
                valid(tx.execute("INSERT INTO annotations (id,book,file,kind,locator,title,body,quote,color,updated,device)
                    SELECT ?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,(SELECT device FROM reading_device)
                    FROM files f JOIN editions e ON e.id=f.edition WHERE e.book=?2 AND f.id=?3",
                    params![id(),m.book,m.file,m.kind,json!(m.anchor).to_string(),m.title,m.body,m.quote,m.color,stamp])?==1)?;
            } else {
                valid(tx.execute("UPDATE annotations SET title=?,body=?,color=?,updated=?,revision=revision+1,device=(SELECT device FROM reading_device)
                  WHERE id=? AND book=? AND file=? AND kind=? AND revision=?",params![m.title,m.body,m.color,stamp,m.id,m.book,m.file,m.kind,m.revision])?==1)?;
            }
            Value::Null
        },
        Remove{id,revision}=>{
            valid(tx.execute("DELETE FROM annotations WHERE id=? AND revision=?",params![id,revision])?==1)?;
            Value::Null
        },
        Goal{minutes}=>{
            tx.execute("UPDATE reading_device SET goal=?",[minutes])?;
            Value::Null
        },
        Clear=>{
            tx.execute("DELETE FROM cloud_samples",[])?;
            tx.execute("DELETE FROM reading_sessions",[])?;
            tx.execute("UPDATE reading_progress SET started=NULL,completed=NULL,last_read=NULL,updated=?,revision=revision+1,device=(SELECT device FROM reading_device)",[stamp])?;
            Value::Null
        },
        Check=>{
            let ok:bool=tx.query_row("SELECT (SELECT quick_check FROM pragma_quick_check LIMIT 1)='ok'
              AND NOT EXISTS(SELECT 1 FROM pragma_foreign_key_check)
              AND NOT EXISTS(SELECT 1 FROM reading_sessions WHERE active!=ended-started)
              AND NOT EXISTS(SELECT 1 FROM reading_progress WHERE fraction>furthest OR NOT json_valid(locator))",[],|r|r.get(0))?;
            if !ok {log("warn","database.inconsistent")}
            let counts=rows(&tx,"SELECT json_object('positions',(SELECT count(*) FROM reading_progress WHERE file IS NOT NULL),
                'sessions',count(*),'interrupted',count(*) FILTER(WHERE state='interrupted'),
                'idle',count(*) FILTER(WHERE state IN ('idle','sleep')),'marks',(SELECT count(*) FROM annotations))
                FROM reading_sessions",[])?.pop();
            json!({"ok":ok,"counts":counts})
        },
        Event{event}=>{
            match event.as_str(){
              "anchor"=>log("warn","annotation.anchor_unavailable"),
              "restored"=>log("info","bookmark.restored"),
              "summary"=>log("info","statistics.calculated"),
              _=>return Err(rusqlite::Error::InvalidQuery)
            }
            Value::Null
        }
    };
    tx.commit()?;
    Ok(result)
}

pub(crate) fn apply(
    catalog: &Catalog,
    request: Request,
) -> std::result::Result<Value, &'static str> {
    let finished = match &request {
        Request::Status { book, status } if status == "finished" => Some(book.clone()),
        _ => None,
    };
    let mut db = database::open(&catalog.path).map_err(|_| "database")?;
    let result = handle(&mut db, request).map_err(|_| {
        log("warn", "activity.failed");
        "database"
    })?;
    if let Some(book) = finished {
        crate::network::cache::evict_finished(catalog, &mut db, &book).map_err(|_| {
            log("warn", "network.eviction_failed");
            "cacheCleanup"
        })?;
    }
    Ok(result)
}

#[tauri::command]
pub async fn activity(
    app: tauri::AppHandle,
    request: Request,
) -> std::result::Result<Value, &'static str> {
    tauri::async_runtime::spawn_blocking(move || apply(&app.state::<Catalog>(), request))
        .await
        .map_err(|_| "database")?
}

#[cfg(test)]
pub fn sample() -> Checkpoint {
    Checkpoint {
        id: id(),
        revision: 1,
        started: now() - 10000,
        active: 1000,
        mode: "paged".into(),
        state: "active".into(),
        initial: Anchor {
            key: "1".into(),
            offset: 0,
            ratio: 0.,
        },
        section: 1,
        adapter: "UTF-8".into(),
        words: 0,
        pages: 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Request::*;
    fn setup() -> Result<Connection> {
        let mut db = Connection::open_in_memory()?;
        db.pragma_update(None, "foreign_keys", true)?;
        database::migrate(&mut db)?;
        db.execute_batch(
            "INSERT INTO libraries(id,name) VALUES('l','Shelf');
         INSERT INTO books(id,library) VALUES('b','l');
         INSERT INTO editions VALUES('e','b','');
         INSERT INTO files VALUES('f','l','e','fp','TXT',50000,'','','{}');
         UPDATE books SET preferred='f';",
        )?;
        Ok(db)
    }
    fn save(db: &mut Connection, c: &Checkpoint, x: f64) -> Result<()> {
        c.persist(
            db,
            "b",
            "f",
            &Anchor {
                key: "1".into(),
                offset: (x * 100.) as u32,
                ratio: x,
            },
            x,
        )
    }
    #[test]
    fn snapshot_includes_statistics_dimensions_and_origin() -> Result<()> {
        let mut db = setup()?;
        db.execute(
            "UPDATE files SET metadata=?",
            [json!({"author":"A","genres":"Novel","publisher":"P","language":"de"}).to_string()],
        )?;
        save(&mut db, &sample(), 0.25)?;
        let snap = handle(&mut db, Snapshot)?;
        let book = &snap["books"][0];
        assert_eq!(book["genres"], "Novel");
        assert_eq!(book["author"], "A");
        assert_eq!(book["publisher"], "P");
        assert_eq!(book["language"], "de");
        assert_eq!(book["fraction"], 0.25);
        assert_eq!(snap["inventory"][0]["unread"], 0);
        assert_eq!(snap["device"], snap["sessions"][0]["device"]);
        Ok(())
    }
    #[test]
    fn metrics_keep_unread_inventory_separate_and_exclude_history_only_samples() -> Result<()> {
        let mut db = setup()?;
        assert_eq!(
            handle(&mut db, Snapshot)?["inventory"],
            json!([{"library":"l","name":"Shelf","count":1,"unread":1}])
        );
        let c = sample();
        save(&mut db, &c, 0.2)?;
        db.execute_batch(
            "INSERT INTO cloud_samples VALUES('h','history','b','f','{}'),
          ('s','statistics','b','f',json_object('words',42));
          INSERT INTO cloud_samples SELECT id,'statistics',book,file,'{}' FROM reading_sessions;",
        )?;
        let data = handle(&mut db, Metrics { book: None })?;
        assert_eq!(data["inventory"], 1);
        assert_eq!(data["sessions"].as_array().unwrap().len(), 2);
        assert!(data["sessions"][0].get("initial").is_none());
        assert_eq!(data["sessions"][1]["words"], 42);
        assert_eq!(
            handle(
                &mut db,
                Metrics {
                    book: Some("other".into())
                }
            )?["sessions"],
            json!([])
        );
        Ok(())
    }
    #[test]
    fn replay_crash_and_forget() -> Result<()> {
        let mut db = setup()?;
        let mut c = sample();
        save(&mut db, &c, 0.8)?;
        save(&mut db, &c, 0.5)?;
        let p = || Progress { book: "b".into() };
        assert_eq!(handle(&mut db, p())?["latest"], 0.8);
        c.revision += 1;
        c.active = 2000;
        save(&mut db, &c, 0.4)?;
        let progress = handle(&mut db, p())?;
        assert_eq!(progress["furthest"], 0.8);
        assert_eq!(progress["latest"], 0.4);
        recover(&db)?;
        recover(&db)?;
        c.revision += 3;
        c.active = 5000;
        save(&mut db, &c, 0.9)?;
        let data = handle(&mut db, Snapshot)?;
        let sessions = data["sessions"].as_array().unwrap();
        assert_eq!(sessions.len(), 1);
        assert_eq!(sessions[0]["state"], "interrupted");
        assert_eq!(sessions[0]["active"], 2000);
        assert_eq!(sessions[0]["final"]["offset"], 40);
        assert_eq!(handle(&mut db, Check)?["ok"], true);
        handle(&mut db, Clear)?;
        save(&mut db, &c, 0.9)?;
        assert_eq!(handle(&mut db, Snapshot)?["sessions"], json!([]));
        assert_eq!(handle(&mut db, p())?["latest"], 0.4);
        assert_eq!(handle(&mut db, p())?["lastRead"], Value::Null);
        Ok(())
    }
    #[test]
    fn shelf_progress_tracks_saved_position_and_manual_status() -> Result<()> {
        let mut db = setup()?;
        let shelf = |db: &Connection| -> Result<Value> {
            let item: String = db.query_row(include_str!("books.sql"), ["l"], |r| r.get(0))?;
            Ok(serde_json::from_str(&item).unwrap())
        };
        assert!(shelf(&db)?["progress"].is_null());
        save(&mut db, &sample(), 0.42)?;
        assert_eq!(shelf(&db)?["progress"], 0.42);
        for status in ["finished", "unread"] {
            handle(
                &mut db,
                Status {
                    book: "b".into(),
                    status: status.into(),
                },
            )?;
            assert_eq!(shelf(&db)?["status"], status);
        }
        assert!(shelf(&db)?["progress"].is_null());
        assert_eq!(
            handle(&mut db, Progress { book: "b".into() })?["latest"],
            0.42
        );
        Ok(())
    }
    #[test]
    fn manual_reread_then_reset_preserves_sessions() -> Result<()> {
        let mut db = setup()?;
        for status in ["finished", "rereading"] {
            handle(
                &mut db,
                Status {
                    book: "b".into(),
                    status: status.into(),
                },
            )?;
        }
        save(&mut db, &sample(), 0.15)?;
        let snap = handle(&mut db, Snapshot)?;
        assert_eq!(snap["books"][0]["status"], "rereading");
        assert!(snap["books"][0]["completed"].is_number());
        handle(&mut db, Reset { book: "b".into() })?;
        assert!(handle(&mut db, Progress { book: "b".into() })?.is_null());
        save(&mut db, &sample(), 0.1)?;
        assert_eq!(
            handle(&mut db, Snapshot)?["sessions"]
                .as_array()
                .unwrap()
                .len(),
            2
        );
        assert!(
            handle(&mut db, Progress { book: "b".into() })?["revision"]
                .as_i64()
                .unwrap()
                > 3
        );
        Ok(())
    }
    #[test]
    fn selection_bookmark_retains_text_and_color_until_removed() -> Result<()> {
        let mut db = setup()?;
        let mark = json!({"id":"","book":"b","file":"f","kind":"bookmark","title":"","body":"",
            "quote":"two words\nnext paragraph","color":"gold","revision":0,"anchor":sample().initial});
        let put = |db: &mut Connection, value| {
            handle(
                db,
                Put {
                    mark: serde_json::from_value(value).unwrap(),
                },
            )
        };
        let read = |db: &mut Connection| {
            handle(
                db,
                Marks {
                    book: Some("b".into()),
                },
            )
        };
        put(&mut db, mark.clone())?;
        let mut saved = read(&mut db)?[0].clone();
        assert_eq!(saved["kind"], "bookmark");
        assert_eq!(saved["anchor"], mark["anchor"]);
        saved["color"] = json!("mint");
        put(&mut db, saved.clone())?;
        let entries = read(&mut db)?;
        assert_eq!(entries[0]["quote"], mark["quote"]);
        assert_eq!(entries[0]["color"], "mint");
        let id = saved["id"].as_str().unwrap().to_string();
        handle(&mut db, Remove { id, revision: 2 })?;
        for (kind, quote) in [
            ("bookmark", " ".into()),
            ("bookmark", "a".repeat(4097)),
            ("note", "text".into()),
            ("highlight", String::new()),
            ("annotation", String::new()),
        ] {
            let mut invalid = mark.clone();
            invalid["kind"] = json!(kind);
            invalid["body"] = json!("memo");
            invalid["quote"] = json!(quote);
            assert!(put(&mut db, invalid).is_err());
        }
        assert_eq!(read(&mut db)?, json!([]));
        Ok(())
    }

    #[test]
    fn marks_revision_conflict_tombstone_and_atomic_failure() -> Result<()> {
        let mut db = setup()?;
        let mut m = Mark {
            id: String::new(),
            book: "b".into(),
            file: "f".into(),
            kind: "annotation".into(),
            title: "test".into(),
            body: "memo".into(),
            quote: "one".into(),
            color: "sky".into(),
            revision: 0,
            anchor: sample().initial,
        };
        let put = |db: &mut Connection, m: Mark| handle(db, Put { mark: m });
        m.file = "other".into();
        assert!(put(&mut db, m).is_err());
        let mark = json!({"id":"","book":"b","file":"f","kind":"bookmark","title":"My title","body":"memo","quote":"","color":"mint","revision":0,"anchor":sample().initial});
        put(&mut db, serde_json::from_value(mark).unwrap())?;
        let mut entry = handle(&mut db, Marks { book: None })?[0].clone();
        entry["body"] = json!("new");
        put(&mut db, serde_json::from_value(entry.clone()).unwrap())?;
        assert!(put(&mut db, serde_json::from_value(entry.clone()).unwrap()).is_err());
        let id = entry["id"].as_str().unwrap().to_string();
        handle(&mut db, Remove { id, revision: 2 })?;
        assert_eq!(handle(&mut db, Marks { book: None })?, json!([]));
        assert_eq!(
            db.query_row(
                "SELECT revision FROM reading_deletions WHERE entity='mark'",
                [],
                |r| r.get::<_, u32>(0)
            )?,
            3
        );
        assert!(save(&mut db, &sample(), 2.0).is_err());
        assert_eq!(handle(&mut db, Snapshot)?["sessions"], json!([]));
        Ok(())
    }
}
