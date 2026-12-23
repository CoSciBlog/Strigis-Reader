use super::*;
fn url() -> Url {
    Url::parse("https://shelf.invalid/root/").unwrap()
}
#[test]
fn atom_search_details_and_origin_isolation() {
    let mut session = Session::default();
    let page=json!(feed::parse_feed(br#"<feed xmlns="http://www.w3.org/2005/Atom"><title>Books</title>
    <link rel="next" href="next"/><link rel="search" href="/search.xml" type="application/opensearchdescription+xml"/>
    <entry><title>Winter</title><author><name>Fox</name></author><summary>Test</summary>
    <link href="book" type="application/atom+xml;type=entry" rel="alternate"/>
    <link rel="http://opds-spec.org/image/thumbnail" href="cover"/>
    <link rel="http://opds-spec.org/acquisition" href="a.epub" type="application/epub+zip"/>
    <link rel="http://opds-spec.org/acquisition" href="https://else.invalid/a" type="application/pdf"/>
    </entry></feed>"#,&url(),&mut session).unwrap());
    assert_eq!(page["items"][0]["author"], "Fox");
    assert_eq!(page["items"][0]["formats"].as_array().unwrap().len(), 1);
    assert_eq!(session.targets.len(), 5);
    assert!(!page.to_string().contains("https://"));
    let t=feed::search_template(br#"<OpenSearchDescription><Url type="application/atom+xml" template="/?q={searchTerms}"/></OpenSearchDescription>"#).unwrap();
    let search = template(&url(), &t).unwrap();
    assert_eq!(
        query_url(&search, "a &b").unwrap().query(),
        Some("q=a%20%26b")
    );
    assert!(
        feed::parse_feed(
            br#"<!DOCTYPE feed [<!ENTITY x "bad">]><feed>&x;</feed>"#,
            &url(),
            &mut session
        )
        .is_err()
    );
}
#[test]
fn opds_two_formats_groups_and_templates() {
    let mut session = Session::default();
    let v = json!({"metadata":{"title":"Shelf"},"links":[{"rel":["search"],"href":"/find{?query}"}],"navigation":[{"title":"Index","href":"/index"}],"groups":[{"publications":[{"metadata":{"title":{"en":"Fog"},"author":[{"name":"Sun"}]},"images":[{"href":"a.png"}],"links":[
        {"rel":"http://opds-spec.org/acquisition/open-access","type":"application/pdf","href":"doc"},
        {"rel":"http://opds-spec.org/acquisition","type":"text/plain","href":"plain"},
        {"rel":"http://opds-spec.org/acquisition/borrow","type":"application/pdf","href":"loan"}
    ]}]}]});
    let p = feed::parse_feed(v.to_string().as_bytes(), &url(), &mut session).unwrap();
    assert_eq!(
        query_url(&session.targets[&p.search].0, "a")
            .unwrap()
            .query(),
        Some("query=a")
    );
    let page = json!(p);
    assert_eq!(page["items"][1]["formats"].as_array().unwrap().len(), 2);
    for input in [
        "//host.invalid",
        "javascript:void(0)",
        "file:///tmp",
        "http://shelf.invalid",
        "https://u@shelf.invalid/",
    ] {
        assert!(resolve(&url(), input).is_err())
    }
}
#[test]
fn stream_cancel_validation_and_offline_import() -> Result<()> {
    let temp = tempfile::tempdir().unwrap();
    let c = Catalog::new(temp.path().join("db"));
    let mut db = database::open(&c.path).db()?;
    database::migrate(&mut db).db()?;
    db.execute("INSERT INTO libraries(id,name) VALUES('l','Shelf')", [])
        .db()?;
    let client = Client::default();
    let mut out = vec![];
    let input = b"Synthetic local text. A voyage across a sea of salt.";
    assert_eq!(
        client.stream(input.as_slice(), &mut out, 5, 0, |_| Ok(())),
        Err("limit")
    );
    assert_eq!(
        client.stream(input.as_slice(), &mut out, 100, 98, |_| Ok(())),
        Err("invalid")
    );
    client.cancel.store(true, Ordering::Release);
    assert_eq!(
        client.stream(input.as_slice(), &mut out, 100, 0, |_| Ok(())),
        Err("cancelled")
    );
    client.cancel.store(false, Ordering::Release);
    crate::maintenance::ensure_private(&c.downloads(false)).unwrap();
    for format in ["EPUB", "TXT", "TXT"] {
        let mut file = tempfile::NamedTempFile::new_in(c.downloads(false)).unwrap();
        let fp = client.stream(input.as_slice(), &mut file, 100, 0, |_| Ok(()))?;
        let result =
            crate::scan::downloaded(&c, &mut db, "l", file, (format, "Fog"), &fp, &client.cancel);
        assert_eq!(result.is_ok(), format == "TXT");
    }
    let reference: String = db
        .query_row("SELECT locator FROM file_references", [], |r| r.get(0))
        .db()?;
    assert_eq!(
        std::fs::read(c.downloaded(&reference).unwrap()).unwrap(),
        input
    );
    assert_eq!(
        db.query_row("SELECT count(*) FROM books", [], |r| r.get::<_, u32>(0))
            .db()?,
        1
    );
    Ok(())
}
#[cfg(windows)]
#[test]
fn catalog_credentials_stay_sealed() -> Result<()> {
    let mut db = Connection::open_in_memory().db()?;
    database::migrate(&mut db).db()?;
    let password = id();
    let user = id();
    add(
        &db,
        "Shelf",
        url().as_str(),
        user.clone(),
        password.clone(),
        |s| platform::protect(true, s),
    )?;
    let public = list(&db)?.to_string();
    let sealed: String = db
        .query_row("SELECT sealed FROM feeds", [], |r| r.get(0))
        .db()?;
    for secret in [&user, &password] {
        assert!(!public.contains(secret) && !sealed.contains(secret))
    }
    let unlocked: Auth = parse(&platform::protect(false, &sealed)?)?;
    assert!(unlocked.user == user && unlocked.password == password);
    Ok(())
}

#[test]
fn offline_metadata_follows_pages_and_survives_failed_rebuild() -> Result<()> {
    let mut db = Connection::open_in_memory().db()?;
    db.pragma_update(None, "foreign_keys", true).db()?;
    database::migrate(&mut db).db()?;
    db.execute(
        "INSERT INTO feeds VALUES('f','Demo','https://shelf.invalid','')",
        [],
    )
    .db()?;
    let data=br#"<feed xmlns="http://www.w3.org/2005/Atom"><title>Books</title>
    <link rel="next" href="/root/next"/><entry><title>Winter</title><author><name>Fox</name></author>
    <link rel="http://opds-spec.org/acquisition" href="/a.epub?private=true" type="application/epub+zip"/>
    </entry></feed>"#;
    let mut calls = 0;
    let count = index::build(
        &mut db,
        "f",
        &url(),
        |_| {
            calls += 1;
            Ok(data.to_vec())
        },
        || Ok(()),
    )?;
    assert_eq!(calls, 2);
    assert_eq!(count, 1);
    assert!(index::build(&mut db, "f", &url(), |_| Err("network"), || Ok(())).is_err());
    let saved = index::search(&db, "f", "foX", 0)?;
    assert_eq!(saved[0]["title"], "Winter");
    assert!(!saved.to_string().contains("private"));
    db.execute("DELETE FROM feeds", []).db()?;
    assert_eq!(index::search(&db, "f", "", 0)?, json!([]));
    Ok(())
}
