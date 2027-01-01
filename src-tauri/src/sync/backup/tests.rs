use super::*;
use crate::sync::tests::{Device, Memory};
fn portable() -> Value {
    json!({"settings":{"language":"de","start":"home"},"appearance":{"theme":"dark","density":"compact","fontSize":105,"accent":"#000000","highContrast":false,"reducedMotion":true},
    "profiles":{"version":1,"layers":{},"controls":{},"widgets":{},"saved":[]},"books":{}})
}
fn groups() -> BTreeSet<String> {
    [
        "bookmarks",
        "libraries",
        "settings",
        "metadata",
        "favorites",
        "profiles",
        "statistics",
        "sessions",
        "progress",
        "annotations",
        "appearance",
        "sync",
    ]
    .iter()
    .map(|k| k.to_string())
    .collect()
}
fn options(replace: bool) -> model::Options {
    model::Options {
        categories: groups(),
        mapping: BTreeMap::from([("lib".into(), "lib".into())]),
        replace,
        credentials: false,
    }
}
fn no_secrets(_: bool, _: &str) -> Result<String> {
    panic!("unexpected vault call")
}

#[test]
fn round_trip_merge_replace_and_selective_restore() -> Result<()> {
    let mut a = Device::new("PRIVATE-PATH", b"PRIVATE-BOOK");
    a.mark("bookmark");
    a.db.execute(
        "UPDATE annotations SET quote='saved passage',color='rose' WHERE kind='bookmark'",
        [],
    )
    .db()?;
    a.mark("note");
    a.position(0.7);
    a.db.execute_batch("INSERT INTO favorites SELECT id FROM books;INSERT INTO metadata SELECT id,'{\"title\":\"New\"}' FROM books;").db()?;
    a.db.execute_batch("INSERT INTO feeds VALUES('secret','PRIVATE-OPDS','https://private.invalid','PRIVATE-LOGIN');
    INSERT INTO cloud_events SELECT id,0,'PRIVATE-PROBE',NULL,0,1 FROM cloud_profiles;").db()?;
    let archive = snapshot(&a.db, groups(), &portable(), false, &no_secrets)?;
    let bytes = encode(&archive, "")?;
    let body = String::from_utf8(envelope::decode("backup/v1", "", &bytes)?).unwrap();
    for token in [
        "PRIVATE-PATH",
        "PRIVATE-BOOK",
        "PRIVATE-COVER",
        "PRIVATE-FOLDER",
        "PRIVATE-OPDS",
        "private.invalid",
        "PRIVATE-LOGIN",
        "PRIVATE-PROBE",
        "password",
        "passphrase",
        "sealed",
        "login",
    ] {
        assert!(!body.contains(token))
    }
    let a = decode(&bytes, "")?;
    let mut b = Device::new("other", b"PRIVATE-BOOK");
    b.db.execute("DELETE FROM cloud_profiles", []).db()?;
    b.position(0.2);
    let mut opts = options(false);
    opts.categories = BTreeSet::from(["bookmarks".into()]);
    restore(&mut b.db, &a, opts, &portable(), &no_secrets)?;
    assert_eq!(b.count("annotations"), 1);
    assert_eq!(
        b.db.query_row("SELECT quote,color FROM annotations", [], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })
        .db()?,
        ("saved passage".into(), "rose".into())
    );
    restore(&mut b.db, &a, options(false), &portable(), &no_secrets)?;
    assert_eq!(b.count("annotations"), 2);
    assert_eq!(b.count("reading_sessions"), 2);
    assert_eq!(b.count("favorites"), 1);
    assert_eq!(b.count("metadata"), 1);
    assert!(list(&b.db)?["accounts"].as_array().unwrap().is_empty());
    assert_eq!(
        b.db.query_row("SELECT fraction FROM reading_progress", [], |r| r
            .get::<_, f64>(0))
            .db()?,
        0.2
    );
    restore(&mut b.db, &a, options(true), &portable(), &no_secrets)?;
    assert_eq!(
        b.db.query_row("SELECT fraction FROM reading_progress", [], |r| r
            .get::<_, f64>(0))
            .db()?,
        0.7
    );
    assert_eq!(b.count("local_backups"), 1);
    assert_eq!(pending(&b.db)?["data"]["settings"]["language"], "de");
    assert_eq!(b.count("books"), 1);
    Ok(())
}
#[test]
fn invalid_version_corruption_and_webdav_write_recovery() -> Result<()> {
    let a = Device::new("file", b"test");
    let mut archive = snapshot(&a.db, groups(), &portable(), false, &no_secrets)?;
    let mut bytes = encode(&archive, "")?;
    let mut remote = Memory::default();
    replace_remote(&mut remote, &bytes, "")?;
    let fetched = remote.fetch()?.unwrap();
    decode(&fetched.data, "")?;
    bytes[0] = 0;
    assert!(decode(&bytes, "").is_err());
    remote.replace(Some(&fetched.tag), &bytes)?;
    assert!(replace_remote(&mut remote, &fetched.data, "").is_err());
    for version in [0, 2] {
        archive.version = version;
        let old = envelope::encode("backup/v1", "", serde_json::to_vec(&archive).unwrap())?;
        assert!(matches!(decode(&old, ""), Err("version")));
    }
    Ok(())
}
#[test]
fn rollback_on_late_collision_and_retention() -> Result<()> {
    let mut d = Device::new("file", b"book");
    let mut image = snapshot(&d.db, groups(), &portable(), false, &no_secrets)?;
    let other = Device::new("elsewhere", b"book");

    d.db.execute_batch("UPDATE reading_device SET goal=55;UPDATE storage_policy SET retention=2")
        .db()?;
    let saved = encode(&image, "")?;
    for _ in 0..4 {
        store(&d.db, &saved, false, false)?;
    }
    assert_eq!(d.count("local_backups"), 2);
    let mut extra = snapshot(&other.db, groups(), &portable(), false, &no_secrets)?;
    let mut shelf = extra.shelves.pop().unwrap();
    shelf.id = "other".into();
    shelf.config = None;
    image.shelves.push(shelf);
    let mut choices = options(true);
    choices.mapping.insert("other".into(), "lib".into());
    assert_eq!(
        restore(&mut d.db, &image, choices, &portable(), &no_secrets),
        Err("scope")
    );
    assert_eq!(
        d.db.query_row("SELECT goal FROM reading_device", [], |r| r
            .get::<_, u32>(0))
            .db()?,
        55
    );
    assert!(pending(&d.db)?.is_null());
    assert_eq!(list(&d.db)?["rows"][0]["safety"], 0);
    Ok(())
}
#[cfg(windows)]
#[test]
fn credential_export_requires_password_and_new_binding_stays_disabled() -> Result<()> {
    use crate::sync::tests::{profile, secret};
    let mut d = Device::new("file", b"book");
    d.db.execute("DELETE FROM cloud_profiles", []).db()?;
    let auth = secret();
    let password = auth.password.clone();
    save(&d.db, profile(), auth, &platform::protect)?;
    let image = snapshot(&d.db, groups(), &portable(), true, &platform::protect)?;
    assert_eq!(encode(&image, ""), Err("credentials"));
    let pass = id();
    let bytes = encode(&image, &pass)?;
    assert!(!String::from_utf8_lossy(&bytes).contains(&password));
    assert!(matches!(decode(&bytes, &id()), Err("crypto")));
    let image = decode(&bytes, &pass)?;
    assert!(
        !image
            .describe(&d.db, "token")?
            .to_string()
            .contains(&password)
    );
    d.db.execute("DELETE FROM cloud_profiles", []).db()?;
    let mut o = options(false);
    o.credentials = true;
    restore(&mut d.db, &image, o, &portable(), &platform::protect)?;
    let sealed: String =
        d.db.query_row(
            "SELECT sealed FROM cloud_profiles WHERE json_extract(config,'$.enabled')=0",
            [],
            |r| r.get(0),
        )
        .db()?;
    assert!(!sealed.contains(&password));
    assert!(parse::<Secret>(&platform::protect(false, &sealed)?)?.password == password);
    Ok(())
}

#[test]
fn app_account_backup_is_independent_of_library_mapping() -> Result<()> {
    let mut d = Device::new("local", b"work");
    d.db.execute("DELETE FROM cloud_profiles", []).db()?;
    let mut p = crate::sync::tests::profile();
    p.library = APP_SCOPE.into();
    save(&d.db, p, crate::sync::tests::secret(), &|_, _| Ok(id()))?;
    let image = snapshot(&d.db, groups(), &portable(), false, &no_secrets)?;
    let image = decode(&encode(&image, "")?, "")?;
    d.db.execute("DELETE FROM cloud_profiles", []).db()?;
    let mut o = options(false);
    o.mapping.clear();
    restore(&mut d.db, &image, o, &portable(), &no_secrets)?;
    assert!(d.db.query_row("SELECT library IS NULL AND sealed='' AND json_extract(config,'$.enabled')=0 FROM cloud_profiles",[],|r|r.get::<_,bool>(0)).db()?);
    Ok(())
}
