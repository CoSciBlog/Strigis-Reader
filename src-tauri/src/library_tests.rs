use super::{
    catalog::*,
    database,
    formats::{Embedded, MetadataProvider},
    storage::{Entry, Native, Storage},
};
use Request::*;
use serde_json::{Value, json};
use std::{
    fs::{self, File},
    io::{self, Cursor, Write},
    sync::atomic::Ordering,
};
use tempfile::{TempDir, tempdir};

#[test]
fn opds_sources_persist_share_and_unlink_without_copying_logins() {
    let f = Fixture::new();
    let db = database::open(&f.state.path).unwrap();
    db.execute_batch(
        "INSERT INTO feeds VALUES('a','Shelf A','https://private.invalid','sealed'),
        ('b','Shelf B','https://other.invalid','');",
    )
    .unwrap();
    let run = |req| f.state.handle(&Native, req);
    let create = |catalogs| CreateWithSource {
        name: "Online".into(),
        source: InitialSource::Opds { catalogs },
    };
    assert!(run(create(vec!["a".into(), "missing".into()])).is_err());
    assert_eq!(run(List).unwrap().as_array().unwrap().len(), 1);
    let id = run(create(vec!["b".into(), "a".into()]))
        .unwrap()
        .as_str()
        .unwrap()
        .to_owned();
    let set = |catalogs| SetCatalogs {
        library: f.lib.clone(),
        catalogs,
    };
    run(set(vec!["a".into()])).unwrap();
    assert!(run(set(vec!["b".into(), "unknown".into()])).is_err());
    let reopened = Catalog::new(f.state.path.clone());
    let summary = |id: &str| {
        reopened
            .handle(&Native, List)
            .unwrap()
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["id"] == id)
            .unwrap()
            .clone()
    };
    assert_eq!(
        summary(&id)["catalogs"],
        json!([{"id":"a","name":"Shelf A"},{"id":"b","name":"Shelf B"}])
    );
    assert_eq!(summary(&id)["hasSources"], 0);
    assert_eq!(
        summary(&f.lib)["catalogs"],
        json!([{"id":"a","name":"Shelf A"}])
    );
    run(set(vec![])).unwrap();
    assert_eq!(summary(&f.lib)["catalogs"], json!([]));
    db.execute("DELETE FROM feeds WHERE id='b'", []).unwrap();
    assert_eq!(summary(&id)["catalogs"].as_array().unwrap().len(), 1);
    run(Remove { library: id }).unwrap();
    assert_eq!(
        db.query_row("SELECT count(*) FROM library_catalogs", [], |r| r
            .get::<_, i64>(0))
            .unwrap(),
        0
    );
    assert_eq!(
        db.query_row("SELECT count(*) FROM feeds", [], |r| r.get::<_, i64>(0))
            .unwrap(),
        1
    );
}

struct Fixture {
    dir: TempDir,
    state: Catalog,
    lib: String,
}
impl Fixture {
    fn new() -> Self {
        let dir = tempdir().unwrap();
        let state = Catalog::new(dir.path().join("test.db"));
        let mut db = database::open(&state.path).unwrap();
        db.pragma_update(None, "journal_mode", "WAL").unwrap();
        database::migrate(&mut db).unwrap();
        let lib = state
            .handle(&Native, Create { name: "棚".into() })
            .unwrap()
            .as_str()
            .unwrap()
            .to_owned();
        fs::create_dir(dir.path().join("Bücher")).unwrap();
        Self { dir, state, lib }
    }
    fn books(&self) -> Value {
        self.state
            .handle(
                &Native,
                Books {
                    library: self.lib.clone(),
                },
            )
            .unwrap()["items"]
            .take()
    }
    fn source(&self) -> String {
        self.dir.path().join("Bücher").to_str().unwrap().into()
    }
    fn request(&self, mode: Mode) -> Request {
        Scan {
            library: self.lib.clone(),
            mode,
        }
    }
    fn scan(&self, mode: Mode) -> Value {
        self.state
            .handle(&Pick(self.source()), self.request(mode))
            .unwrap()
    }
}
struct Pick(String);
impl Storage for Pick {
    fn pick(&self, _: &str) -> io::Result<Vec<String>> {
        Ok(vec![self.0.clone()])
    }
    fn open(&self, s: &str) -> io::Result<File> {
        Native.open(s)
    }
    fn list(&self, s: &str, d: bool) -> io::Result<Vec<Entry>> {
        Native.list(s, d)
    }
}
#[test]
fn deep_local_scan_allows_folder_selection_and_creation() {
    struct Tree<'a>(&'a Fixture);
    impl Storage for Tree<'_> {
        fn pick(&self, _: &str) -> io::Result<Vec<String>> {
            Ok(vec!["0".into()])
        }
        fn list(&self, uri: &str, _: bool) -> io::Result<Vec<Entry>> {
            let depth: usize = uri.parse().unwrap();
            if depth == 0 {
                let pick = Pick(self.0.source());
                let ticket = self.0.state.handle(&pick, PickFolder).unwrap();
                self.0
                    .state
                    .handle(
                        &pick,
                        CreateWithSource {
                            name: "Another".into(),
                            source: InitialSource::Folder {
                                ticket: ticket["ticket"].as_str().unwrap().into(),
                            },
                        },
                    )
                    .unwrap();
            }
            if depth == 45 {
                return Native.list(&self.0.source(), true);
            }
            Ok(vec![Entry {
                name: "x".repeat(100),
                locator: (depth + 1).to_string(),
                directory: true,
                size: 0,
                stamp: 0,
            }])
        }
        fn open(&self, uri: &str) -> io::Result<File> {
            Native.open(uri)
        }
    }
    let fixture = Fixture::new();
    fs::write(fixture.dir.path().join("Bücher/book.txt"), "A book").unwrap();
    let report = fixture
        .state
        .handle(&Tree(&fixture), fixture.request(Mode::Folder))
        .unwrap();
    assert_eq!(report["added"], 1);
    assert_eq!(report["failed"], 0);
    assert_eq!(
        fixture
            .state
            .handle(&Native, List)
            .unwrap()
            .as_array()
            .unwrap()
            .len(),
        2
    );
}

#[test]
fn incremental_unicode_move_duplicate_missing_and_relink() {
    let env = Fixture::new();
    let folder = env.dir.path().join("Bücher");
    let child = folder.join("世界");
    fs::create_dir(&child).unwrap();
    let a = folder.join("Été.txt");
    let b = child.join("夏.txt");
    fs::write(&a, "Only one copy").unwrap();
    fs::copy(&a, &b).unwrap();
    let report = env.scan(Mode::Folder);
    assert_eq!(report["added"], 1);
    assert_eq!(report["duplicates"], 1);
    let before = env.books();
    assert_eq!(env.scan(Mode::Refresh)["unchanged"], 2);
    fs::remove_file(a).unwrap();
    let c = folder.join("新.txt");
    fs::rename(b, &c).unwrap();
    assert_eq!(env.scan(Mode::Refresh)["missing"], 0);
    assert_eq!(env.books()[0]["id"], before[0]["id"]);
    let new = env.dir.path().join("別.txt");
    fs::rename(c, &new).unwrap();
    assert_eq!(env.scan(Mode::Refresh)["missing"], 1);
    let req = || Relink {
        file: before[0]["preferred"].as_str().unwrap().into(),
    };
    let pick = Pick(new.to_str().unwrap().into());
    fs::write(&new, "unrelated").unwrap();
    assert_eq!(env.state.handle(&pick, req()).unwrap_err().0, "mismatch");
    fs::write(&new, "Only one copy").unwrap();
    assert_eq!(env.state.handle(&pick, req()).unwrap()["missing"], 0);
    assert_eq!(env.books()[0]["id"], before[0]["id"]);
}

#[test]
fn direct_read_returns_one_matching_summary_without_other_libraries() {
    let env = Fixture::new();
    let folder = env.dir.path().join("Bücher");
    fs::write(folder.join("first.txt"), "First story").unwrap();
    fs::write(folder.join("second.txt"), "Second story").unwrap();
    env.scan(Mode::Folder);
    let list = env.books();
    assert_eq!(list.as_array().unwrap().len(), 2);
    let lookup = |library: &str, book: &str| {
        env.state
            .handle(
                &Native,
                ReadTarget {
                    library: library.into(),
                    book: book.into(),
                },
            )
            .unwrap()
    };
    let id = list[1]["id"].as_str().unwrap();
    assert_eq!(lookup(&env.lib, id), list[1]);
    assert!(lookup("other", id).is_null());
    assert!(lookup(&env.lib, "missing").is_null());
}

#[test]
fn folders_include_empty_descendants_and_refresh_by_source() {
    let env = Fixture::new();
    let folder = env.dir.path().join("Bücher/世界");
    fs::create_dir_all(folder.join("empty")).unwrap();
    fs::write(folder.join("one.txt"), "A short story").unwrap();
    env.scan(Mode::Folder);
    let list = || {
        env.state
            .handle(
                &Native,
                Books {
                    library: env.lib.clone(),
                },
            )
            .unwrap()
    };
    let data = list();
    let root = &data["roots"][0];
    assert_eq!(root["name"], "Bücher");
    assert_eq!(root["network"], 0);
    assert_eq!(root["paths"], json!(["世界/", "世界/empty/"]));
    let loc = &data["items"][0]["files"][0]["locations"][0];
    assert_eq!(loc["source"], root["id"]);
    assert_eq!(loc["relative"], "世界/");
    assert_eq!(loc["folder"], "Bücher/世界/");
    assert!(
        !data.to_string().contains(
            env.dir
                .path()
                .file_name()
                .unwrap()
                .to_string_lossy()
                .as_ref()
        )
    );
    fs::remove_dir(folder.join("empty")).unwrap();
    env.scan(Mode::Refresh);
    assert_eq!(list()["roots"][0]["paths"], json!(["世界/"]));
}

#[test]
fn managed_files_and_independent_libraries() {
    let env = Fixture::new();
    let lib = env.lib.clone();
    env.state
        .handle(
            &Native,
            Configure {
                name: "棚".into(),
                library: lib.clone(),
                recursive: false,
                refresh_on_start: true,
                evict_finished: false,
                folder_view: false,
                root_pins: Default::default(),
                copy: true,
            },
        )
        .unwrap();
    let original = env.dir.path().join("Bücher/Anfang.txt");
    fs::write(&original, "Once").unwrap();
    fs::create_dir(env.dir.path().join("Bücher/x")).unwrap();
    fs::write(env.dir.path().join("Bücher/x/y.txt"), "Nested").unwrap();
    assert_eq!(env.scan(Mode::Folder)["added"], 1);
    let other = env
        .state
        .handle(
            &Native,
            Create {
                name: "Other".into(),
            },
        )
        .unwrap()
        .as_str()
        .unwrap()
        .to_owned();
    env.state
        .handle(
            &Pick(env.source()),
            Scan {
                library: other,
                mode: Mode::Folder,
            },
        )
        .unwrap();
    assert_eq!(env.books().as_array().unwrap().len(), 1);
    fs::rename(&original, env.dir.path().join("original.txt")).unwrap();
    assert_eq!(env.scan(Mode::Refresh)["missing"], 0);
    env.state.handle(&Native, Remove { library: lib }).unwrap();
    assert_eq!(
        fs::read_to_string(env.dir.path().join("original.txt")).unwrap(),
        "Once"
    );
    assert_eq!(env.state.copies().read_dir().unwrap().count(), 1);
    assert_eq!(
        env.state
            .handle(&Native, List)
            .unwrap()
            .as_array()
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn flat_collections_keep_members_when_renamed_and_never_implicitly_include_a_library() {
    let env = Fixture::new();
    let request = |r| env.state.handle(&Native, r).unwrap();
    fs::write(env.dir.path().join("Bücher/Here.txt"), "A").unwrap();
    fs::write(env.dir.path().join("Bücher/There.txt"), "B").unwrap();
    env.scan(Mode::Folder);
    assert_eq!(request(List)[0]["collections"], json!([]));
    let create = |lib: &str, name: &str| {
        request(Collection {
            library: lib.into(),
            name: name.into(),
        })
        .as_str()
        .unwrap()
        .to_string()
    };
    let id = create(&env.lib, "Read next");
    let shelf = || {
        request(CollectionBooks {
            id: id.clone(),
            library: env.lib.clone(),
        })
    };
    let candidates = || request(Candidates { id: id.clone() });
    assert_eq!(shelf(), json!([]));
    assert_eq!(candidates().as_array().unwrap().len(), 2);
    let book = candidates()[0]["id"].as_str().unwrap().to_owned();
    let assign = |books, enabled| Assign {
        books,
        collection: id.clone(),
        enabled,
    };
    assert!(
        env.state
            .handle(&Native, assign(vec![book.clone(), "missing".into()], true))
            .is_err()
    );
    assert_eq!(shelf(), json!([]));
    request(assign(vec![book.clone(), book.clone()], true));
    assert_eq!(candidates().as_array().unwrap().len(), 1);
    create(&env.lib, "Z");
    let rename = |name: &str| RenameCollection {
        id: id.clone(),
        name: name.into(),
    };
    assert!(env.state.handle(&Native, rename("Z")).is_err());
    assert!(env.state.handle(&Native, rename(" ")).is_err());
    request(rename("  A  "));
    assert_eq!(
        request(List)[0]["collections"][0],
        json!({"id":id,"name":"A","bookCount":1})
    );
    assert_eq!(shelf()[0]["id"], book);
    let other = request(Create { name: "New".into() });
    let other_id = create(other.as_str().unwrap(), "A");
    assert!(
        env.state
            .handle(
                &Native,
                Assign {
                    books: vec![book.clone()],
                    collection: other_id.clone(),
                    enabled: true
                }
            )
            .is_err()
    );
    assert_eq!(request(Candidates { id: other_id }), json!([]));
    request(assign(vec![book.clone()], false));
    assert_eq!(shelf(), json!([]));
    request(assign(vec![book], true));
    request(DeleteCollection { id });
    assert_eq!(env.books().as_array().unwrap().len(), 2);
    assert_eq!(env.books()[0]["collections"], json!([]));
}

#[test]
fn grouping_manual_metadata_and_batch_operations() {
    let env = Fixture::new();
    let dir = env.dir.path().join("Bücher");
    fs::write(dir.join("Atlas.txt"), "Original").unwrap();
    fs::write(
        dir.join("Atlas.pdf"),
        "%PDF-1.6\n1 0 obj << /Title (Atlas) >> endobj\nstartxref\n0\n%%EOF",
    )
    .unwrap();
    fs::write(dir.join("corrupt.epub"), "PK\x03\x04bad").unwrap();
    fs::write(dir.join("ignored.xyz"), "test").unwrap();
    let report = env.scan(Mode::Folder);
    assert_eq!(report["invalid"], 1);
    assert_eq!(report["unsupported"], 1);
    let data = env.books();
    assert_eq!(data.as_array().unwrap().len(), 1);
    let files = data[0]["files"].as_array().unwrap();
    assert_eq!(files.len(), 2);
    assert!(files[0]["locations"].is_array());
    let book = data[0]["id"].as_str().unwrap().to_owned();
    let request = |v| env.state.handle(&Native, v).unwrap();
    let mut meta = request(Details { book: book.clone() });
    meta["title"] = json!("My Atlas");
    meta["series"] = json!("Maps");
    meta["tags"] = json!("a,b,a");
    request(Save {
        book: book.clone(),
        data: Box::new(serde_json::from_value(meta).unwrap()),
    });
    request(Prefer {
        book: book.clone(),
        file: files[1]["id"].as_str().unwrap().into(),
    });
    request(Favorite {
        books: vec![book.clone()],
        enabled: true,
    });
    let collection = request(Collection {
        library: env.lib.clone(),
        name: "Travel".into(),
    });
    request(Assign {
        books: vec![book.clone()],
        collection: collection.as_str().unwrap().into(),
        enabled: true,
    });
    let changed = env.books();
    assert_eq!(changed[0]["preferred"], files[1]["id"]);
    assert_eq!(changed[0]["collections"][0], collection);
    assert_eq!(changed[0]["tags"].as_array().unwrap().len(), 2);
    assert_eq!(request(Home)["added"][0]["title"], "My Atlas");
    assert_eq!(request(Home)["favorites"][0]["title"], "My Atlas");
    // A changed preference must not redirect a saved anchor to another format.
    let db = database::open(&env.state.path).unwrap();
    db.execute(
        "INSERT INTO reading_progress(book,file,locator,fraction,furthest,updated,last_read)
         VALUES(?,?,'{}',0.3,0.8,100,100)",
        [&book, files[0]["id"].as_str().unwrap()],
    )
    .unwrap();
    let recent = request(Resume);
    assert_eq!(recent["file"], files[0]["id"]);
    assert_eq!(recent["title"], "My Atlas");
    assert_eq!(recent["progress"], 0.3);
    request(Reset { book });
    assert_eq!(env.books()[0]["title"], "Atlas");
    assert_eq!(
        fs::read_to_string(dir.join("Atlas.txt")).unwrap(),
        "Original"
    );
}

#[test]
fn resume_skips_inactive_and_unavailable_books_beyond_the_home_shelf() {
    let env = Fixture::new();
    let recent = || env.state.handle(&Native, Resume).unwrap();
    assert!(recent().is_null());
    for i in 0..7 {
        fs::write(
            env.dir.path().join(format!("Bücher/Book{i}.txt")),
            format!("Text {i}"),
        )
        .unwrap();
    }
    env.scan(Mode::Folder);
    let db = database::open(&env.state.path).unwrap();
    let books = env.books();
    for (i, status) in [
        "reading",
        "rereading",
        "finished",
        "abandoned",
        "unread",
        "reading",
        "reading",
    ]
    .iter()
    .enumerate()
    {
        db.execute(
            "INSERT INTO reading_progress(book,file,locator,fraction,updated,last_read,status)
             VALUES(?,?,'{}',0,1,?,?)",
            rusqlite::params![
                books[i]["id"].as_str(),
                books[i]["preferred"].as_str(),
                i as i64,
                status
            ],
        )
        .unwrap();
    }
    assert_eq!(recent()["id"], books[6]["id"]);
    db.execute(
        "UPDATE file_references SET missing=1 WHERE file=?",
        [books[6]["preferred"].as_str()],
    )
    .unwrap();
    db.execute(
        "UPDATE file_references SET locator='network:hint' WHERE file=?",
        [books[5]["preferred"].as_str()],
    )
    .unwrap();
    assert_eq!(recent()["id"], books[1]["id"]);
    db.execute("DELETE FROM reading_progress WHERE status='rereading'", [])
        .unwrap();
    assert_eq!(recent()["id"], books[0]["id"]);
    db.execute("UPDATE reading_progress SET last_read=NULL", [])
        .unwrap();
    assert!(recent().is_null());
}

struct Provider<'a> {
    env: &'a Fixture,
    deny: bool,
    interrupt: bool,
}
impl Storage for Provider<'_> {
    fn pick(&self, _: &str) -> io::Result<Vec<String>> {
        Ok(vec!["content://provider/tree/shelf".into()])
    }
    fn list(&self, uri: &str, d: bool) -> io::Result<Vec<Entry>> {
        assert!(d && uri.starts_with("content://"));
        if self.deny {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        Ok((0..1000)
            .map(|i| Entry {
                locator: format!("content://provider/document/{i}"),
                name: format!("Book {i}.txt"),
                directory: false,
                size: -1,
                stamp: 0,
            })
            .collect())
    }
    fn open(&self, uri: &str) -> io::Result<File> {
        if self.interrupt && uri.ends_with("/10") {
            self.env.state.cancel.store(true, Ordering::Relaxed)
        }
        let mut file = tempfile::tempfile()?;
        file.write_all(uri.as_bytes())?;
        std::io::Seek::rewind(&mut file)?;
        Ok(file)
    }
}
#[test]
fn android_content_uri_provider_contract_cancel_resume_and_revocation() {
    let env = Fixture::new();
    let mut storage = Provider {
        env: &env,
        deny: false,
        interrupt: true,
    };
    let scan = |s: &Provider, mode| env.state.handle(s, env.request(mode)).unwrap();
    let partial = scan(&storage, Mode::Folder);
    assert_eq!(partial["added"], 10);
    assert_eq!(partial["cancelled"], true);
    storage.interrupt = false;
    let report = scan(&storage, Mode::Refresh);
    assert_eq!(report["added"], 990);
    assert_eq!(report["duplicates"], 10);
    storage.deny = true;
    let denied = scan(&storage, Mode::Refresh);
    assert_eq!(denied["denied"], 1);
    assert_eq!(denied["missing"], 0);
    storage.deny = false;
    storage.interrupt = true;
    assert_eq!(scan(&storage, Mode::Refresh)["missing"], 0);
    let data = env.books();
    assert_eq!(data.as_array().unwrap().len(), 1000);
    assert!(!data.to_string().contains("content://"));
}

fn png() -> Vec<u8> {
    let mut buf = Cursor::new(Vec::new());
    image::RgbImage::new(24, 32)
        .write_to(&mut buf, image::ImageFormat::Png)
        .unwrap();
    buf.into_inner()
}
fn archive(entries: &[(&str, &[u8])]) -> File {
    let mut zip = zip::ZipWriter::new(tempfile::tempfile().unwrap());
    for (name, data) in entries {
        zip.start_file(*name, zip::write::SimpleFileOptions::default())
            .unwrap();
        zip.write_all(data).unwrap();
    }
    zip.finish().unwrap()
}
fn write_comic(path: std::path::PathBuf) {
    use std::io::Seek;
    let mut comic = archive(&[("page.png", &png())]);
    comic.rewind().unwrap();
    io::copy(&mut comic, &mut File::create(path).unwrap()).unwrap();
}

#[test]
fn rescan_finds_new_files_and_restores_generated_but_not_manual_covers() {
    let env = Fixture::new();
    let folder = env.dir.path().join("Bücher");
    write_comic(folder.join("Book.cbz"));
    assert_eq!(env.scan(Mode::Folder)["added"], 1);
    let original = env.books()[0].clone();
    let book = original["id"].as_str().unwrap();
    assert!(original["cover"].is_string());
    let cover = || {
        env.books()
            .as_array()
            .unwrap()
            .iter()
            .find(|item| item["id"] == book)
            .unwrap()["cover"]
            .clone()
    };
    let db = database::open(&env.state.path).unwrap();
    db.execute("DELETE FROM covers WHERE book=?", [book])
        .unwrap();
    assert_eq!(env.scan(Mode::Startup)["reloaded"], 0);
    assert!(cover().is_null());
    fs::write(folder.join("new.txt"), "Second book").unwrap();
    let report = env.scan(Mode::Rescan);
    assert_eq!(report["added"], 1);
    assert_eq!(report["reloaded"], 1);
    assert_eq!(report["unchanged"], 1);
    let regenerated = cover();
    assert!(regenerated.is_string());
    assert_eq!(env.scan(Mode::Rescan)["reloaded"], 1);
    assert_ne!(cover(), regenerated);
    artwork(&db, book, &png(), true).unwrap();
    let manual = cover();
    assert_eq!(env.scan(Mode::Rescan)["reloaded"], 0);
    assert_eq!(cover(), manual);
    assert_eq!(env.books().as_array().unwrap().len(), 2);
}

#[test]
fn epub_comic_and_manual_cover() {
    let mut epub=archive(&[("mimetype",b"application/epub+zip"),("META-INF/container.xml",br#"<container><rootfile full-path="Book/main.opf"/></container>"#),
 ("Book/main.opf",br#"<package><metadata><title>A Shore</title><creator>Sam</creator><meta name="calibre:series" content="Ocean"/></metadata><manifest><item properties="cover-image" href="cover.png"/></manifest></package>"#),
 ("Book/cover.png",&png())]);
    let p = Embedded.inspect(&mut epub, "changed.bin").unwrap();
    assert_eq!(p.format, "EPUB");
    assert_eq!(p.data.series, "Ocean");
    assert_eq!(p.cover.unwrap(), png());
    let mut comic = archive(&[
        ("01.png", &png()),
        (
            "ComicInfo.xml",
            b"<ComicInfo><Writer>Lee</Writer></ComicInfo>",
        ),
    ]);
    let p = Embedded.inspect(&mut comic, "page.cbz").unwrap();
    assert_eq!(p.format, "CBZ");
    assert_eq!(p.data.author, "Lee");
    let env = Fixture::new();
    let path = env.dir.path().join("art.png");
    fs::write(&path, png()).unwrap();
    fs::write(env.dir.path().join("Bücher/page.txt"), "Content").unwrap();
    env.scan(Mode::Folder);
    env.state
        .handle(
            &Pick(path.to_str().unwrap().into()),
            Cover {
                book: env.books()[0]["id"].as_str().unwrap().into(),
            },
        )
        .unwrap();
    let book = &env.books()[0];
    let db = database::open(&env.state.path).unwrap();
    db.execute(
        "INSERT INTO reading_progress(book,file,locator,fraction,furthest,updated,last_read)
         VALUES(?,?,'{}',0.4,0.4,100,100)",
        [
            book["id"].as_str().unwrap(),
            book["preferred"].as_str().unwrap(),
        ],
    )
    .unwrap();
    let home = env.state.handle(&Native, Home).unwrap();
    for shelf in ["added", "opened"] {
        assert_eq!(home[shelf][0]["cover"], book["cover"]);
        assert!(home[shelf][0]["remoteFile"].is_null());
    }
    assert_eq!(home["opened"][0]["progress"], 0.4);
    let image = env
        .state
        .handle(
            &Native,
            Image {
                id: env.books()[0]["cover"].as_str().unwrap().into(),
            },
        )
        .unwrap();
    assert!(
        image
            .as_str()
            .unwrap()
            .starts_with("data:image/jpeg;base64,")
    );
}

#[test]
fn fb2_palm_formats_and_bad_input() {
    let inspect = |b: &[u8], name: &str| {
        let mut f = tempfile::tempfile().unwrap();
        f.write_all(b).unwrap();
        Embedded.inspect(&mut f, name)
    };
    let p=inspect(b"<FictionBook><description><title-info><book-title>Wind</book-title><author><last-name>Wu</last-name></author></title-info></description></FictionBook>","story.fb2").unwrap();
    assert_eq!(p.data.author, "Wu");
    assert_eq!(p.format, "FB2");
    for (version, format) in [(6, "MOBI"), (8, "AZW3")] {
        let mut b = vec![0; 400];
        b[60..68].copy_from_slice(b"BOOKMOBI");
        b[77] = 2;
        b[81] = 100;
        b[86..90].copy_from_slice(&390u32.to_be_bytes());
        b[116..120].copy_from_slice(b"MOBI");
        b[123] = 116;
        b[139] = version;
        b[187] = 140;
        b[191] = 3;
        b[240..243].copy_from_slice(b"Sky");
        let p = inspect(&b, "sky.book").unwrap();
        assert_eq!(p.format, format);
        assert_eq!(p.data.title, "Sky");
        b[113] = 1;
        assert!(inspect(&b, "sky.book").is_err());
    }
    for data in [
        b"PK\x03\x04".as_slice(),
        b"%PDF-truncated",
        b"\0invalid",
        b"<!DOCTYPE x><FictionBook/>",
    ] {
        assert!(inspect(data, "bad.epub").is_err())
    }
}
#[test]
fn different_edition_ids_can_share_a_work_without_combining_same_format_files() {
    let env = Fixture::new();
    let folder = env.dir.path().join("Bücher");
    fs::write(folder.join("wind.fb2"),"<FictionBook><description><title-info><book-title>Wind</book-title><author><last-name>Wu</last-name></author></title-info><publish-info><isbn>9780000000001</isbn></publish-info></description></FictionBook>").unwrap();
    for name in ["one", "two"] {
        let package = format!(
            "<package><metadata><title>WIND</title><creator>Wu</creator><identifier>{name}</identifier></metadata></package>"
        );
        let mut epub = archive(&[
            ("mimetype", b"application/epub+zip"),
            (
                "META-INF/container.xml",
                br#"<container><rootfile full-path="main.opf"/></container>"#,
            ),
            ("main.opf", package.as_bytes()),
        ]);
        std::io::Seek::rewind(&mut epub).unwrap();
        let mut out = File::create(folder.join(format!("{name}.epub"))).unwrap();
        std::io::copy(&mut epub, &mut out).unwrap();
    }
    let report = env.scan(Mode::Folder);
    assert_eq!(report["added"], 3);
    let items = env.books();
    assert_eq!(items.as_array().unwrap().len(), 2);
    assert!(
        items
            .as_array()
            .unwrap()
            .iter()
            .any(|b| b["files"].as_array().unwrap().len() == 2)
    );
    assert_eq!(items[0]["files"][0]["locations"][0]["folder"], "Bücher/");
}

#[test]
fn overview_renames_in_place_and_removes_only_the_selected_library() {
    let env = Fixture::new();
    let original = env.dir.path().join("Bücher/example.txt");
    fs::write(&original, "A story").unwrap();
    env.scan(Mode::Folder);
    let before = env.books();
    let action = |r| env.state.handle(&Native, r);
    let other = action(Create {
        name: "Second".into(),
    })
    .unwrap();
    let rename = |name: &str| {
        action(Configure {
            recursive: false,
            copy: true,
            refresh_on_start: true,
            evict_finished: true,
            folder_view: true,
            root_pins: Default::default(),
            library: env.lib.clone(),
            name: name.into(),
        })
    };
    for name in [" ", " Second ", &"x".repeat(513)] {
        assert_eq!(rename(name).unwrap_err().0, "name");
    }
    let unchanged = action(List).unwrap();
    let row = unchanged
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["id"] == env.lib)
        .unwrap();
    assert_eq!(row["recursive"], 1);
    assert_eq!(row["copy"], 0);
    assert_eq!(row["evictFinished"], 0);
    assert_eq!(row["folderView"], 0);
    rename("  Bücherregal  ").unwrap();
    let list = Catalog::new(env.state.path.clone())
        .handle(&Native, List)
        .unwrap();
    assert!(
        list.as_array()
            .unwrap()
            .iter()
            .any(|r| r["id"] == other && r["folderView"] == 0)
    );
    let shelf = list
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["id"] == env.lib)
        .unwrap();
    assert_eq!(shelf["name"], "Bücherregal");
    assert_eq!(shelf["bookCount"], 1);
    assert_eq!(shelf["recursive"], 0);
    assert_eq!(shelf["copy"], 1);
    assert_eq!(shelf["evictFinished"], 1);
    assert_eq!(shelf["folderView"], 1);
    assert_eq!(before, env.books());
    action(Remove {
        library: env.lib.clone(),
    })
    .unwrap();
    let remaining = action(List).unwrap();
    assert_eq!(remaining.as_array().unwrap().len(), 1);
    assert_eq!(remaining[0]["id"], other);
    assert_eq!(remaining[0]["bookCount"], 0);
    assert_eq!(fs::read_to_string(original).unwrap(), "A story");
}

#[test]
fn picking_a_folder_is_private_cancellable_and_single_use() {
    let env = Fixture::new();
    let pick = || env.state.handle(&Pick(env.source()), PickFolder).unwrap();
    let action = |r| env.state.handle(&Native, r);
    let create = |choice: &Value, name: &str| {
        action(
            serde_json::from_value(json!({
                "op":"createWithSource", "name":name,
                "source":{"kind":"folder", "ticket":choice["ticket"]}
            }))
            .unwrap(),
        )
    };
    let first = pick();
    assert_eq!(first["label"], "Bücher");
    assert!(
        !first
            .to_string()
            .contains(env.dir.path().file_name().unwrap().to_str().unwrap())
    );
    action(DiscardFolder {
        ticket: first["ticket"].as_str().unwrap().to_owned(),
    })
    .unwrap();
    assert_eq!(create(&first, "Unused").unwrap_err().0, "cancelled");
    let selection = pick();
    assert_eq!(create(&selection, "棚").unwrap_err().0, "name");
    assert_eq!(action(List).unwrap().as_array().unwrap().len(), 1);
    fs::write(env.dir.path().join("Bücher/example.txt"), "A story").unwrap();
    let library = create(&selection, "New")
        .unwrap()
        .as_str()
        .unwrap()
        .to_owned();
    assert_eq!(create(&selection, "Again").unwrap_err().0, "cancelled");
    assert_eq!(action(List).unwrap().as_array().unwrap().len(), 2);
    let report = action(Scan {
        library,
        mode: Mode::Refresh,
    })
    .unwrap();
    assert_eq!(report["added"], 1);
    assert_eq!(env.books(), json!([]));
}

#[test]
fn startup_refresh_respects_preferences_and_manual_override() {
    let env = Fixture::new();
    let list = || env.state.handle(&Native, List).unwrap()[0].clone();
    assert_eq!(list()["hasSources"], 0);
    env.scan(Mode::Folder);
    assert_eq!(list()["hasSources"], 1);
    fs::write(env.dir.path().join("Bücher/A.txt"), "First").unwrap();
    assert_eq!(env.scan(Mode::Startup)["added"], 1);
    assert_eq!(env.scan(Mode::Startup)["unchanged"], 1);
    env.state
        .handle(
            &Native,
            Configure {
                library: env.lib.clone(),
                name: "Shelf".into(),
                copy: false,
                recursive: true,
                refresh_on_start: false,
                evict_finished: false,
                folder_view: false,
                root_pins: Default::default(),
            },
        )
        .unwrap();
    assert_eq!(list()["refreshOnStart"], 0);
    fs::write(env.dir.path().join("Bücher/B.txt"), "Second").unwrap();
    assert_eq!(env.scan(Mode::Startup)["visited"], 0);
    assert_eq!(env.scan(Mode::Refresh)["added"], 1);
    assert_eq!(env.books().as_array().unwrap().len(), 2);
}

#[test]
fn subfolder_libraries_are_atomic_private_and_recursive() {
    let env = Fixture::new();
    let root = env.dir.path().join("Bücher");
    fs::create_dir_all(root.join("00WIP/Nested")).unwrap();
    fs::create_dir(root.join("10ToDo")).unwrap();
    fs::create_dir(root.join("棚")).unwrap();
    fs::write(root.join("ignore.txt"), "Outside").unwrap();
    write_comic(root.join("00WIP/Nested/one.cbz"));
    fs::write(root.join("10ToDo/two.txt"), "Another story").unwrap();
    let action = |r| env.state.handle(&Native, r);
    let pick = env.state.handle(&Pick(env.source()), PickFolder).unwrap();
    let preview = || {
        action(PreviewLibraries {
            source: InitialSource::Folder {
                ticket: pick["ticket"].as_str().unwrap().into(),
            },
        })
    };
    let first = preview().unwrap();
    assert_eq!(first["parent"], "Bücher");
    assert_eq!(first["folders"], json!(["00WIP", "10ToDo", "棚"]));
    assert!(
        !first
            .to_string()
            .contains(env.dir.path().file_name().unwrap().to_str().unwrap())
    );
    let create =
        |preview: &Value, folders: &[&str], prefix| {
            action(serde_json::from_value(json!({
        "op":"createLibraries","ticket":preview["ticket"],"folders":folders,"prefix":prefix
    })).unwrap())
        };
    action(DiscardPreview {
        ticket: first["ticket"].as_str().unwrap().into(),
    })
    .unwrap();
    assert_eq!(
        create(&first, &["00WIP"], false).unwrap_err().0,
        "cancelled"
    );
    let selection = preview().unwrap();
    for folders in [
        &[][..],
        &["00WIP", "../other"],
        &["00WIP", "棚"],
        &["00WIP", "00WIP"],
        &["ignore.txt"],
    ] {
        assert!(create(&selection, folders, false).is_err());
        assert_eq!(action(List).unwrap().as_array().unwrap().len(), 1);
    }
    let ids = create(&selection, &["00WIP", "10ToDo"], true).unwrap();
    assert!(preview().is_err());
    assert!(create(&selection, &["10ToDo"], false).is_err());
    let report =
        action(serde_json::from_value(json!({"op":"refreshLibraries","libraries":ids})).unwrap())
            .unwrap();
    assert_eq!(report["added"], 2);
    assert_eq!(report["busy"], false);
    let list = action(List).unwrap();
    assert_eq!(list.as_array().unwrap().len(), 3);
    for name in ["Bücher - 00WIP", "Bücher - 10ToDo"] {
        assert!(
            list.as_array()
                .unwrap()
                .iter()
                .any(|row| row["name"] == name && row["bookCount"] == 1)
        );
    }

    fs::write(root.join("10ToDo/new.txt"), "New arrival").unwrap();
    let rescan = action(RefreshLibraries {
        libraries: serde_json::from_value(ids).unwrap(),
        rescan: true,
    })
    .unwrap();
    assert_eq!(rescan["visited"], 3);
    assert_eq!(rescan["added"], 1);
    assert_eq!(rescan["unchanged"], 2);
    assert_eq!(rescan["reloaded"], 1);
}

/// Keep the regular test small. For comparison set STRIGIS_SCAN_PROFILE=1.
#[test]
fn scan_profile_local() {
    let count = if std::env::var_os("STRIGIS_SCAN_PROFILE").is_some() {
        3000
    } else {
        321
    };
    let fixture = Fixture::new();
    let root = fixture.dir.path().join("Bücher");
    for i in 0..count {
        fs::write(
            root.join(format!("Volume {i}.txt")),
            format!("Text number {i}"),
        )
        .unwrap();
    }
    for (mode, metric) in [
        (Mode::Folder, "added"),
        (Mode::Refresh, "unchanged"),
        (Mode::Rescan, "unchanged"),
    ] {
        let start = std::time::Instant::now();
        let stats = fixture.scan(mode);
        eprintln!("local {count} {metric}: {:?}", start.elapsed());
        assert_eq!(stats[metric], count);
        assert_eq!(stats["visited"], count);
        assert_eq!(stats["failed"], 0);
        assert_eq!(stats["missing"], 0);
    }

    fs::remove_file(root.join("Volume 1.txt")).unwrap();
    fs::write(
        root.join("Volume 2.txt"),
        "Longer text for the revised edition",
    )
    .unwrap();
    let updated = fixture.scan(Mode::Refresh);
    assert_eq!(updated["added"], 1);
    assert_eq!(updated["unchanged"], count - 2);
    assert_eq!(updated["missing"], 2);
}

#[test]
fn local_batch_rolls_back_on_error_and_reuses_identical_files() {
    let f = Fixture::new();
    let folder = f.dir.path().join("Bücher");
    fs::write(folder.join("First.txt"), "First text").unwrap();
    fs::write(folder.join("Second.txt"), "Second text").unwrap();
    let db = database::open(&f.state.path).unwrap();
    db.execute_batch(
        "CREATE TRIGGER stop_batch BEFORE INSERT ON file_references
         WHEN EXISTS(SELECT 1 FROM file_references)
         BEGIN SELECT RAISE(ABORT,'test'); END;",
    )
    .unwrap();
    let err = f
        .state
        .handle(&Pick(f.source()), f.request(Mode::Folder))
        .unwrap_err();
    assert_eq!(err.0, "database");
    assert_eq!(f.state.handle(&Native, Status).unwrap()["added"], 0);
    assert_eq!(
        db.query_row("SELECT count(*) FROM files", [], |r| r.get::<_, i64>(0))
            .unwrap(),
        0
    );

    db.execute_batch("DROP TRIGGER stop_batch").unwrap();
    fs::copy(folder.join("First.txt"), folder.join("Copy.txt")).unwrap();
    let retry = f.scan(Mode::Refresh);
    assert_eq!(retry["added"], 2);
    assert_eq!(retry["duplicates"], 1);
    assert_eq!(f.scan(Mode::Refresh)["unchanged"], 3);
}
