use super::*;
#[test]
fn encryption_roundtrip() {
    let test = crate::catalog::id();
    let data = envelope::encode("shelf", &test, b"fixture".to_vec()).unwrap();
    assert_eq!(envelope::decode("shelf", &test, &data).unwrap(), b"fixture");
    assert!(envelope::decode("other", &test, &data).is_err());
    assert!(envelope::decode("shelf", "", &data).is_err());
}

pub(super) fn secret() -> Secret {
    Secret {
        user: id(),
        password: id(),
        ..Default::default()
    }
}
pub(super) fn profile() -> Profile {
    serde_json::from_value(json!({"id":"","name":"Shelf","provider":"webdav","server":"https://example.invalid","library":"lib","directory":"Private","profile":"reading","encrypted":false,"enabled":true,"timeout":5,"interval":0,"startup":false,"resume":false,"onClose":false,"wifi":false,"mobile":false,"categories":CATEGORIES})).unwrap()
}

#[derive(Default)]
pub(super) struct Memory {
    bytes: Vec<u8>,
    interrupt: bool,
    writes: usize,
}
impl Provider for Memory {
    fn probe(&mut self) -> Result<()> {
        Ok(())
    }
    fn fetch(&mut self) -> Result<Option<dav::Object>> {
        Ok((!self.bytes.is_empty()).then(|| dav::Object {
            tag: hash(&self.bytes),
            data: self.bytes.clone(),
        }))
    }
    fn replace(&mut self, expected: Option<&str>, bytes: &[u8]) -> Result<()> {
        require(
            expected == self.fetch()?.as_ref().map(|o| o.tag.as_str()),
            "changed",
        )?;
        self.bytes = bytes.to_vec();
        self.writes += 1;
        require(!std::mem::take(&mut self.interrupt), "network")
    }
}
pub(super) struct Device {
    pub(super) db: Connection,
    p: Profile,
    book: String,
    file: String,
}
impl Device {
    pub(super) fn new(locator: &str, content: &[u8]) -> Self {
        let mut db = Connection::open_in_memory().unwrap();
        db.pragma_update(None, "foreign_keys", true).unwrap();
        database::migrate(&mut db).unwrap();
        let book = id();
        let file = id();
        db.execute("INSERT INTO libraries(id,name) VALUES('lib','Shelf')", [])
            .unwrap();
        db.execute("INSERT INTO books(id,library) VALUES(?,'lib')", [&book])
            .unwrap();
        db.execute("INSERT INTO editions VALUES('ed',?,'identifier')", [&book])
            .unwrap();
        db.execute(
            "INSERT INTO files VALUES(?,'lib','ed',?,'TXT',42,'','work','{}')",
            params![file, hash(content)],
        )
        .unwrap();
        db.execute("UPDATE books SET preferred=?", [&file]).unwrap();
        db.execute(
            "INSERT INTO covers(id,book,manual,jpeg) VALUES('c',?,1,?)",
            params![book, b"PRIVATE-COVER"],
        )
        .unwrap();
        db.execute(
            "INSERT INTO sources VALUES('s','lib',?,'PRIVATE-SOURCE',0,0)",
            [locator],
        )
        .unwrap();
        db.execute(
            "INSERT INTO file_references VALUES('s',?,?,'PRIVATE-FOLDER','PRIVATE-BOOK',1,42,0,'')",
            params![locator, file],
        )
        .unwrap();
        let p = save(&db, profile(), secret(), &|_, _| Ok(id())).unwrap();
        Self { db, p, book, file }
    }
    pub(super) fn position(&mut self, x: f64) {
        crate::activity::sample()
            .persist(
                &mut self.db,
                &self.book,
                &self.file,
                &crate::reader::Anchor {
                    key: "1".into(),
                    offset: (x * 100.) as u32,
                    ratio: x,
                },
                x,
            )
            .unwrap();
        crate::activity::recover(&self.db).unwrap();
    }
    pub(super) fn mark(&self, kind: &str) {
        self.db.execute("INSERT INTO annotations (id,book,file,kind,locator,body,updated,title) VALUES(?,?,?,?,?,?,?,?)",params![id(),self.book,self.file,kind,json!({"key":"1","offset":1,"ratio":0.1}).to_string(),"PRIVATE-NOTE",now(),"Bookmark"]).unwrap();
    }
    fn state(&self) -> State {
        load(&self.db, &self.p.id).unwrap().1
    }
    fn sync(&mut self, server: &mut Memory) -> Result<Metrics> {
        let mut m = Metrics::default();
        transfer(&mut self.db, &self.p, &Value::Null, "", server, &mut m)?;
        Ok(m)
    }
    pub(super) fn count(&self, table: &str) -> i64 {
        self.db
            .query_row(&format!("SELECT count(*) FROM {table}"), [], |r| r.get(0))
            .unwrap()
    }
}
fn pair() -> (Device, Device, Memory) {
    (
        Device::new("C:/PRIVATE-WIN/Ö.txt", b"PRIVATE-BOOK"),
        Device::new("content://PRIVATE-ANDROID/123", b"PRIVATE-BOOK"),
        Memory::default(),
    )
}
#[test]
fn offline_two_devices_interruption_deletions_and_no_file_uploads() -> Result<()> {
    let (mut a, mut b, mut server) = pair();
    a.position(0.45);
    for kind in ["bookmark", "note", "annotation", "highlight"] {
        a.mark(kind)
    }
    a.db.execute_batch("INSERT INTO favorites SELECT id FROM books; INSERT INTO collections VALUES('one','lib','Reading list'); INSERT INTO members SELECT 'one',id FROM books;
    INSERT INTO metadata SELECT id,'{\"title\":\"New title\"}' FROM books;").unwrap();
    assert_eq!(
        run(
            &mut a.db,
            &a.p.id,
            Value::Null,
            false,
            "offline",
            &|_| panic!()
        ),
        Err("offline")
    );
    let pending = a.count("cloud_queue");
    assert!(pending >= 10);
    assert_eq!(
        run(
            &mut a.db,
            &a.p.id,
            Value::Null,
            true,
            "offline",
            &|_| panic!()
        ),
        Err("offline")
    );
    assert_eq!(a.count("cloud_queue"), pending);
    let status = list(&mut a.db, &Value::Null)?;
    assert_eq!(status[0]["requested"], 1);
    assert_eq!(status[0]["events"][0]["probe"], 1);
    assert_eq!(status[0]["events"][1]["probe"], 0);
    assert!(!status.to_string().contains("PRIVATE-"));
    server.interrupt = true;
    assert!(matches!(a.sync(&mut server), Err("network")));
    assert_eq!(a.state().generation, 0);
    assert_eq!(a.sync(&mut server)?.uploaded, 0);
    assert_eq!(server.writes, 1);
    assert_eq!(a.count("cloud_queue"), 0);
    let body = String::from_utf8(envelope::decode("reading", "", &server.bytes)?).unwrap();
    assert!(body.contains("PRIVATE-NOTE"));
    for token in [
        "PRIVATE-BOOK",
        "PRIVATE-WIN",
        "PRIVATE-SOURCE",
        "PRIVATE-FOLDER",
        "PRIVATE-COVER",
        &a.file,
        &a.book,
    ] {
        assert!(!body.contains(token));
    }
    assert!(b.sync(&mut server)?.downloaded > 8);
    assert_eq!(b.count("reading_sessions"), 1);
    assert_eq!(b.count("cloud_samples"), 2);
    assert_eq!(b.count("annotations"), 4);
    for table in ["members", "favorites", "metadata", "reading_progress"] {
        assert_eq!(b.count(table), 1)
    }
    let file: String =
        b.db.query_row("SELECT file FROM reading_progress", [], |r| r.get(0))
            .unwrap();
    assert_eq!(file, b.file);
    let again = b.sync(&mut server)?;
    assert_eq!((again.uploaded, again.downloaded), (0, 0));
    assert_eq!(b.count("reading_sessions"), 1);
    a.db.execute_batch("DELETE FROM annotations;DELETE FROM favorites;DELETE FROM reading_sessions;DELETE FROM reading_progress;DELETE FROM collections").unwrap();
    a.sync(&mut server)?;
    b.sync(&mut server)?;
    for table in [
        "annotations",
        "reading_sessions",
        "cloud_samples",
        "favorites",
        "reading_progress",
        "members",
        "collections",
    ] {
        assert_eq!(b.count(table), 0)
    }
    assert_eq!(b.sync(&mut server)?.uploaded, 0);
    assert_eq!(b.count("files"), 1);
    Ok(())
}
#[test]
fn concurrent_edits_skew_and_stale_review() -> Result<()> {
    let (mut a, mut b, mut remote) = pair();
    a.position(0.1);
    a.sync(&mut remote)?;
    b.sync(&mut remote)?;
    a.position(0.9);
    b.position(0.2);
    a.mark("note");
    b.mark("note");
    b.db.execute(
        "UPDATE reading_progress SET last_read=last_read+3600000",
        [],
    )
    .unwrap();
    a.sync(&mut remote)?;
    b.sync(&mut remote)?;
    let mut s = b.state();
    assert_eq!(s.conflicts.len(), 1);
    assert_eq!(s.conflicts[0].preferred, "local");
    s.conflicts[0].choice = "remote".into();
    update(&b.db, &b.p, &s)?;
    a.position(0.8);
    a.sync(&mut remote)?;
    b.sync(&mut remote)?;
    let mut s = b.state();
    assert!(s.conflicts[0].choice.is_empty());
    s.conflicts[0].choice = "merge".into();
    update(&b.db, &b.p, &s)?;
    b.sync(&mut remote)?;
    a.sync(&mut remote)?;
    for d in [&a, &b] {
        assert_eq!(d.count("annotations"), 2);
        assert!(d.state().conflicts.is_empty());
        let positions: (f64, f64) =
            d.db.query_row("SELECT fraction,furthest FROM reading_progress", [], |r| {
                Ok((r.get(0)?, r.get(1)?))
            })
            .unwrap();
        assert_eq!(positions, (0.2, 0.9));
    }
    Ok(())
}
#[test]
fn editions_require_consent_and_corruption_never_replaces_remote() -> Result<()> {
    let (mut a, _, mut remote) = pair();
    let mut b = Device::new("elsewhere", b"revised edition");
    a.mark("bookmark");
    a.sync(&mut remote)?;
    b.sync(&mut remote)?;
    assert_eq!(b.count("annotations"), 0);
    let mut s = b.state();
    assert_eq!(s.missing.len(), 1);
    s.links
        .insert(s.missing.keys().next().unwrap().clone(), b.file.clone());
    update(&b.db, &b.p, &s)?;
    b.sync(&mut remote)?;
    assert_eq!(b.count("annotations"), 1);
    let before = remote.writes;
    b.mark("highlight");
    remote.bytes[0] = 0;
    assert!(matches!(b.sync(&mut remote), Err("invalid")));
    remote.bytes.clear();
    assert!(matches!(b.sync(&mut remote), Err("rollback")));
    assert_eq!(before, remote.writes);
    Ok(())
}
#[test]
fn independent_categories_and_encrypted_transfer() -> Result<()> {
    let (mut a, mut b, mut server) = pair();
    let pass = id();
    a.mark("note");
    a.position(0.5);
    for d in [&mut a, &mut b] {
        d.p.categories = BTreeSet::from(["history".into()]);
        d.p.encrypted = true;
        transfer(
            &mut d.db,
            &d.p,
            &Value::Null,
            &pass,
            &mut server,
            &mut Metrics::default(),
        )?;
    }
    assert_eq!(b.count("reading_sessions"), 0);
    assert_eq!(b.count("annotations"), 0);
    assert_eq!(b.count("cloud_samples"), 1);
    let data = envelope::decode("reading", &pass, &server.bytes)?;
    let text = String::from_utf8(data).unwrap();
    assert!(!text.contains("PRIVATE") && !text.contains("initial") && !text.contains("words"));
    assert_eq!(
        envelope::decode("reading", &id(), &server.bytes),
        Err("crypto")
    );
    assert_eq!(server.writes, 1);
    Ok(())
}
#[test]
fn url_policy_and_network_limits() {
    let mut p = profile();
    for invalid in [
        "http://example.invalid",
        "https://u@example.invalid",
        "https://example.invalid?param=1",
        "file:///",
    ] {
        p.server = invalid.into();
        assert!(p.validate().is_err())
    }
    p.server = "https://example.invalid/cloud".into();
    p.provider = "nextcloud".into();
    assert_eq!(
        p.target().unwrap(),
        "https://example.invalid/cloud/remote.php/webdav/Private/strigis-v1-reading-plain.json"
    );
    p.encrypted = true;
    assert!(p.target().unwrap().ends_with("-vault.json"));
    assert_eq!(p.network("mobile"), Err("policy"));
    p.wifi = true;
    assert_eq!(p.network("wired"), Err("policy"));
    p.directory = "../".into();
    assert!(p.validate().is_err());
}
#[test]
#[cfg(windows)]
fn protected_accounts_and_exclusive_scopes() -> Result<()> {
    let mut a = Device::new("local", b"a");
    a.db.execute(
        "INSERT INTO libraries(id,name) VALUES('second','Other')",
        [],
    )
    .unwrap();
    let mut p = profile();
    p.library = "second".into();
    p.categories = BTreeSet::from(["bookmarks".into()]);
    assert!(matches!(
        save(&a.db, p.clone(), secret(), &platform::protect),
        Err("scope")
    ));
    p.directory = "separate".into();
    let input = secret();
    let user = input.user.clone();
    let pass = input.password.clone();
    let saved = save(&a.db, p, input, &platform::protect)?;
    let (_, _, blob) = load(&a.db, &saved.id)?;
    let unlocked: Secret = parse(&platform::protect(false, &blob)?)?;
    assert!(unlocked.user == user && unlocked.password == pass);
    save(&a.db, saved, Secret::default(), &platform::protect)?;
    let ui = list(&mut a.db, &Value::Null)?;
    assert_eq!(ui.as_array().unwrap().len(), 2);
    for value in [user, pass] {
        assert!(!blob.contains(&value) && !ui.to_string().contains(&value))
    }
    Ok(())
}

#[test]
fn unchanged_fields_keep_identity_across_format_switches() -> Result<()> {
    let (mut a, _, mut remote) = pair();
    a.db.execute("INSERT INTO favorites SELECT id FROM books", [])
        .unwrap();
    a.sync(&mut remote)?;
    a.db.execute(
        "INSERT INTO files VALUES('extra','lib','ed',?,'EPUB',42,'','work','{}')",
        [hash(b"edition")],
    )
    .unwrap();
    a.db.execute("UPDATE books SET preferred='extra'", [])
        .unwrap();
    let m = a.sync(&mut remote)?;
    assert_eq!((m.uploaded, m.downloaded), (0, 0));
    Ok(())
}
#[test]
fn duplicate_remote_keys_rejected() {
    let record = json!({"device":id(),"rev":1,"modified":1,"book":null,"data":12});
    let duplicate = format!(
        r#"{{"profile":"reading","version":1,"generation":1,"records":{{"goals:global":{record},"goals:global":{record}}}}}"#
    );
    assert!(parse::<Document>(&duplicate).is_err());
}
#[test]
fn portable_settings_wait_for_view_acknowledgement() -> Result<()> {
    let (mut a, mut b, mut remote) = pair();
    let source =
        json!({"settings":{"language":"de","start":"home"},"books":{a.book.clone():{"size":125}}});
    let original = json!({"settings":{"language":"en","start":"home"}});
    transfer(
        &mut a.db,
        &a.p,
        &source,
        "",
        &mut remote,
        &mut Metrics::default(),
    )?;
    transfer(
        &mut b.db,
        &b.p,
        &original,
        "",
        &mut remote,
        &mut Metrics::default(),
    )?;
    let mut s = b.state();
    assert_eq!(s.conflicts[0].key, "settings:global");
    s.conflicts[0].choice = "remote".into();
    update(&b.db, &b.p, &s)?;
    let result = transfer(
        &mut b.db,
        &b.p,
        &original,
        "",
        &mut remote,
        &mut Metrics::default(),
    )?;
    assert_eq!(result["settings"]["language"], "de");
    assert_eq!(result["books"][&b.book]["size"], 125);
    assert!(!b.state().deferred.is_empty());
    assert_eq!(pending(&mut b.db, &b.p, &result, false)?.0, 0);
    assert!(b.state().deferred.is_empty());
    assert_eq!(remote.writes, 1);
    Ok(())
}
#[test]
fn only_allowlisted_records_leave_the_catalog() -> Result<()> {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("Synthetic.txt");
    let payload = format!("Unpublished {}", id());
    std::fs::write(&path, &payload).unwrap();
    let mut device = Device::new(path.to_str().unwrap(), payload.as_bytes());
    device.position(0.7);
    let mut server = Memory::default();
    device.sync(&mut server)?;
    let raw = envelope::decode("reading", "", &server.bytes)?;
    let body = String::from_utf8(raw).unwrap();
    assert!(body.contains(&hash(payload.as_bytes())));
    for forbidden in [
        payload.clone(),
        "Synthetic.txt".into(),
        base64::Engine::encode(&base64::prelude::BASE64_STANDARD, &payload),
    ] {
        assert!(!body.contains(&forbidden));
    }
    assert_eq!(std::fs::read_to_string(path).unwrap(), payload);
    Ok(())
}

#[test]
#[ignore = "synthetic scale profile, run separately with --nocapture"]
fn profile_library_and_queue() -> Result<()> {
    let mut d = Device::new("synthetic", b"fixture");
    let tx = d.db.transaction().db()?;
    tx.execute_batch("INSERT INTO libraries(id,name) VALUES('other','Second');
    WITH RECURSIVE seq(i) AS (VALUES(1) UNION ALL SELECT i+1 FROM seq WHERE i<6000)
    INSERT INTO books(id,library) SELECT printf('b%d',i),iif(i<=3000,'lib','other') FROM seq;
    INSERT INTO editions SELECT 'e'||id,id,'' FROM books WHERE preferred IS NULL;
    INSERT INTO files SELECT 'f'||id,library,'e'||id,printf('%064x',rowid),'TXT',100,'','',json_object('title','Book '||id) FROM books WHERE preferred IS NULL;
    UPDATE books SET preferred='f'||id WHERE preferred IS NULL;
    INSERT INTO favorites SELECT id FROM books;").db()?;
    let t = Instant::now();
    for i in 1..=3000 {
        tx.execute(
            "INSERT INTO covers(id,book,manual,jpeg) VALUES(?1,?1,0,zeroblob(4096))",
            [format!("b{i}")],
        )
        .db()?;
        crate::maintenance::trim_covers(&tx).db()?;
    }
    eprintln!("PROFILE 3000 thumbnails {:?}", t.elapsed());
    for name in ["lib", "other"] {
        let t = Instant::now();
        let mut stmt = tx.prepare(include_str!("../books.sql")).db()?;
        let count = stmt
            .query_map([name], |r| r.get::<_, String>(0))
            .db()?
            .map(|r| serde_json::from_str::<Value>(&r.unwrap()).unwrap())
            .collect::<Vec<_>>()
            .len();
        assert!(count >= 3000);
        eprintln!("PROFILE {count} book summaries {:?}", t.elapsed());
    }
    let state = State::default();
    let local = Local::read(&tx, &d.p, &state, &Value::Null)?;
    let n = queue(&tx, &d.p, &local, &state)?;
    assert!(n >= 3000);
    let writes = tx.total_changes();
    let t = Instant::now();
    for _ in 0..5 {
        assert_eq!(queue(&tx, &d.p, &local, &state)?, n)
    }
    eprintln!(
        "PROFILE 5 refreshes of {n} pending {:?}, {} writes",
        t.elapsed(),
        tx.total_changes() - writes
    );
    assert_eq!(tx.total_changes(), writes);
    Ok(())
}

#[test]
fn shared_login_sets_the_entire_sync_destination_only_for_new_dav_profiles() {
    use crate::network::{Config, Kind};
    let login = |provider| Config {
        provider,
        server: "https://cloud.example".into(),
        path: "Books/Sync".into(),
        user: "reader".into(),
        password: id(),
        allow_plain_ftp: false,
    };
    let mut p = profile();
    let mut account = secret();
    assert!(apply_connection(&mut p, &mut account, login(Kind::Ftp)).is_err());
    let saved = login(Kind::Nextcloud);
    let expected = saved.password.clone();
    apply_connection(&mut p, &mut account, saved).unwrap();
    assert_eq!(p.server, "https://cloud.example");
    assert_eq!(p.provider, "nextcloud");
    assert_eq!(p.directory, "Books/Sync");
    assert_eq!(account.password, expected);
    assert_eq!(account.user, "reader");
    p.id = id();
    assert!(apply_connection(&mut p, &mut account, login(Kind::Webdav)).is_err());
}

fn network_device(online_only: bool) -> Result<Device> {
    let mut d = Device::new("remote:Private/Story.txt", b"fixture");
    d.db.execute_batch(
        "DELETE FROM cloud_profiles;
        UPDATE file_references SET name='Story.txt',folder='Private/';
        UPDATE files SET metadata=json_object('title','Story');",
    )
    .db()?;
    if online_only {
        d.db.execute("UPDATE files SET fingerprint='pending:'||id", [])
            .db()?;
    }
    let mut p = profile();
    p.library = APP_SCOPE.into();
    d.p = save(&d.db, p, secret(), &|_, _| Ok(id()))?;
    Ok(d)
}

#[test]
fn reading_data_matches_an_uncached_listing_and_survives_first_download() -> Result<()> {
    let mut a = network_device(false)?;
    let mut b = network_device(true)?;
    let mut server = Memory::default();
    a.position(0.43);
    a.mark("bookmark");
    a.mark("note");
    a.sync(&mut server)?;
    let raw = String::from_utf8(envelope::decode("reading", "", &server.bytes)?).unwrap();
    assert!(raw.contains("Story.txt"));
    assert!(!raw.contains("Private") && !raw.contains("remote:"));
    b.sync(&mut server)?;
    assert!(b.state().missing.is_empty());
    assert_eq!(b.count("annotations"), 2);
    assert_eq!(
        b.db.query_row(
            "SELECT fraction FROM reading_progress WHERE file=? AND best_file=?",
            params![b.file, b.file],
            |r| r.get::<_, f64>(0)
        )
        .db()?,
        0.43
    );
    assert!(
        b.db.query_row("SELECT fingerprint LIKE 'pending:%' FROM files", [], |r| {
            r.get::<_, bool>(0)
        })
        .db()?
    );
    assert_eq!(b.count("file_references"), 1);
    assert!(matches_listing(&b.db, &b.file, &hash(b"fixture")).db()?);
    assert!(!matches_listing(&b.db, &b.file, &hash(b"other")).db()?);
    assert_eq!(b.sync(&mut server)?.uploaded, 0);
    b.db.execute("DELETE FROM annotations WHERE kind='bookmark'", [])
        .db()?;
    b.sync(&mut server)?;
    a.sync(&mut server)?;
    assert_eq!(a.count("annotations"), 1);
    b.db.execute("UPDATE files SET fingerprint=?", [hash(b"fixture")])
        .db()?;
    assert_eq!(b.sync(&mut server)?.uploaded, 0);
    assert_eq!(b.count("reading_progress"), 1);
    Ok(())
}

#[test]
fn legacy_snapshot_backfills_one_name_and_last_mark_deletion_reaches_online_book() -> Result<()> {
    let mut a = network_device(false)?;
    let mut b = network_device(true)?;
    let mut server = Memory::default();
    a.mark("bookmark");
    a.sync(&mut server)?;
    let mut legacy: Value =
        serde_json::from_slice(&envelope::decode("reading", "", &server.bytes)?).unwrap();
    legacy.as_object_mut().unwrap().remove("books");
    server.bytes = envelope::encode("reading", "", legacy.to_string().into_bytes())?;
    b.sync(&mut server)?;
    assert_eq!(b.count("annotations"), 0);
    assert_eq!(a.sync(&mut server)?.uploaded, 1);
    b.sync(&mut server)?;
    assert_eq!(b.count("annotations"), 1);
    a.db.execute("DELETE FROM annotations", []).db()?;
    a.sync(&mut server)?;
    b.sync(&mut server)?;
    assert_eq!(b.count("annotations"), 0);
    assert_eq!(b.sync(&mut server)?.uploaded, 0);
    Ok(())
}

#[test]
fn ambiguous_listings_do_not_assign_marks_or_publish_unrelated_names() -> Result<()> {
    let mut a = network_device(false)?;
    let mut b = network_device(true)?;
    let mut server = Memory::default();
    a.mark("note");
    a.sync(&mut server)?;
    b.db.execute_batch("INSERT INTO sources VALUES('second','lib','elsewhere','Other',1,0);
        INSERT INTO books(id,library) VALUES('other','lib');
        INSERT INTO editions VALUES('other-ed','other','');
        INSERT INTO files VALUES('other-f','lib','other-ed','pending:other-f','TXT',42,'','','{}');
        UPDATE books SET preferred='other-f' WHERE id='other';
        INSERT INTO file_references VALUES('second','remote:Private/Story.txt','other-f','Private/','Story.txt',1,42,0,'');").db()?;
    b.sync(&mut server)?;
    assert_eq!(b.count("annotations"), 0);
    assert_eq!(b.state().missing.len(), 1);
    b.db.execute(
        "UPDATE file_references SET name='Unrelated.txt' WHERE source='second'",
        [],
    )
    .db()?;
    b.sync(&mut server)?;
    assert_eq!(b.count("annotations"), 1);
    assert_eq!(server.writes, 1);
    let raw = String::from_utf8(envelope::decode("reading", "", &server.bytes)?).unwrap();
    assert!(!raw.contains("Unrelated.txt"));
    Ok(())
}

#[test]
fn unknown_size_requires_a_manual_link_without_downloading() -> Result<()> {
    let mut a = network_device(false)?;
    let mut b = network_device(true)?;
    let mut server = Memory::default();
    a.mark("bookmark");
    a.sync(&mut server)?;
    b.db.execute("UPDATE files SET size=-1", []).db()?;
    b.sync(&mut server)?;
    assert_eq!(b.count("annotations"), 0);
    let view = list(&mut b.db, &Value::Null)?;
    assert_eq!(view[0]["files"][0]["id"], b.file);
    let mut state = b.state();
    state.links.insert(hash(b"fixture"), b.file.clone());
    update(&b.db, &b.p, &state)?;
    b.sync(&mut server)?;
    assert_eq!(b.count("annotations"), 1);
    assert_eq!(server.writes, 1);
    Ok(())
}

#[test]
fn pending_first_upload_keeps_one_address_after_verification() -> Result<()> {
    let mut a = network_device(true)?;
    let mut b = network_device(false)?;
    let mut server = Memory::default();
    a.db.execute("INSERT INTO favorites SELECT id FROM books", [])
        .db()?;
    a.sync(&mut server)?;
    b.sync(&mut server)?;
    assert_eq!(b.count("favorites"), 1);
    b.position(0.4);
    b.sync(&mut server)?;
    a.sync(&mut server)?;
    assert_eq!(a.count("reading_progress"), 1);
    assert_eq!(a.state().books.len(), 1);
    assert_eq!(a.sync(&mut server)?.uploaded, 0);
    a.db.execute("UPDATE files SET fingerprint=?", [hash(b"fixture")])
        .db()?;
    assert_eq!(a.sync(&mut server)?.uploaded, 0);
    Ok(())
}

#[test]
fn mismatch_and_missing_catalog_show_read_only_data_without_import() -> Result<()> {
    let mut a = network_device(false)?;
    let mut b = network_device(true)?;
    let mut server = Memory::default();
    a.position(0.42);
    a.mark("bookmark");
    a.sync(&mut server)?;
    for sql in [
        "UPDATE files SET size=43",
        "UPDATE files SET size=42;UPDATE file_references SET folder='Other/'",
        "UPDATE file_references SET folder='Private/';UPDATE files SET fingerprint=printf('%064x',123)",
        "DELETE FROM libraries",
    ] {
        b.db.execute_batch(sql).db()?;
        b.sync(&mut server)?;
        assert_eq!(b.count("reading_progress"), 0);
        assert_eq!(b.count("annotations"), 0);
        let view = list(&mut b.db, &Value::Null)?;
        let missing = &view[0]["missing"][0];
        assert_eq!(missing["name"], "Story.txt");
        assert_eq!(missing["preview"]["progress"]["fraction"], 0.42);
        assert_eq!(missing["preview"]["marks"][0]["kind"], "bookmark");
    }
    assert_eq!(server.writes, 1);
    Ok(())
}

#[test]
fn app_sync_spans_libraries_without_leaking_memberships() -> Result<()> {
    let (mut a, mut b, mut server) = pair();
    for d in [&mut a, &mut b] {
        d.db.execute("DELETE FROM cloud_profiles", []).db()?;
        let mut p = profile();
        p.library = APP_SCOPE.into();
        d.p = save(&d.db, p, secret(), &|_, _| Ok(id()))?;
        d.db.execute_batch(
            "INSERT INTO libraries(id,name) VALUES('other','Private library');
          INSERT INTO books(id,library) VALUES('otherbook','other');
          INSERT INTO editions VALUES('ed2','otherbook','second');
          INSERT INTO files VALUES('f2','other','ed2',printf('%064x',123),'TXT',100,'','','{}');
          UPDATE books SET preferred='f2' WHERE id='otherbook';",
        )
        .db()?;
    }
    a.position(0.5);
    a.mark("highlight");
    a.db.execute_batch(
        "INSERT INTO favorites SELECT id FROM books;
        INSERT INTO collections VALUES('sci','other','Fiction');
        INSERT INTO members VALUES('sci','otherbook');",
    )
    .db()?;
    a.sync(&mut server)?;
    b.sync(&mut server)?;
    assert_eq!(b.count("favorites"), 2);
    assert_eq!(b.count("annotations"), 1);
    assert_eq!(b.count("reading_progress"), 1);
    assert_eq!(b.count("collections"), 1);
    assert!(
        b.db.query_row("SELECT library='other' FROM collections", [], |r| r
            .get::<_, bool>(0))
            .db()?
    );
    assert_eq!(b.sync(&mut server)?.uploaded, 0);
    b.db.execute("UPDATE files SET fingerprint=(SELECT fingerprint FROM files WHERE library='lib') WHERE id='f2'", []).db()?;
    assert_eq!(pending(&mut b.db, &b.p, &Value::Null, false)?.1, 1);
    assert_eq!(b.sync(&mut server)?.uploaded, 0);
    let (_, state, _) = load(&b.db, &b.p.id)?;
    assert_eq!(state.missing.len(), 1);
    assert!(state.missing.contains_key(&format!("{:064x}", 123)));
    b.db.execute("DELETE FROM libraries WHERE id='other'", [])
        .db()?;
    assert_eq!(b.count("cloud_profiles"), 1);
    assert_eq!(b.sync(&mut server)?.uploaded, 0);
    Ok(())
}

#[test]
fn app_binding_requires_explicit_save_and_keeps_vault_identity() -> Result<()> {
    let mut db = Connection::open_in_memory().db()?;
    database::migrate(&mut db).db()?;
    db.execute("INSERT INTO libraries(id,name) VALUES('lib','Shelf')", [])
        .db()?;
    let vault = |_: bool, s: &str| Ok(s.to_owned());
    let mut p = save(&db, profile(), secret(), &vault)?;
    p.library = APP_SCOPE.into();
    p.directory = "Other/Sync".into();
    let mut p = save(&db, p, Secret::default(), &vault)?;
    assert_eq!(parse::<Secret>(&load(&db, &p.id)?.2)?.binding, p.binding()?);
    p.server = "https://different.invalid".into();
    assert!(matches!(
        save(&db, p, Secret::default(), &vault),
        Err("config")
    ));
    Ok(())
}
