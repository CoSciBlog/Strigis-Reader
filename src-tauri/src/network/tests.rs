use super::*;
use crate::storage::Native;
use std::io::{BufRead, BufReader};
use std::net::TcpListener;
use std::sync::atomic::{AtomicBool, Ordering};

fn config(provider: Kind, server: &str) -> Config {
    Config {
        provider,
        server: server.into(),
        path: String::new(),
        user: String::new(),
        password: String::new(),
        allow_plain_ftp: false,
    }
}

#[test]
fn folder_creation_rejects_non_dav_and_invalid_segments() {
    let mut c = config(Kind::Webdav, "https://cloud.invalid");
    assert_eq!(create_dav_folder(&c, "Notes").unwrap_err().0, "networkAuth");
    c.user = "demo".into();
    c.password = "synthetic".into();
    for name in [
        "", " ", " input", ".", "..", "a/b", "a\\b", "a\nb", "a?", "a#",
    ] {
        assert_eq!(create_dav_folder(&c, name).unwrap_err().0, "folderName");
    }
    c.path = "a".repeat(510);
    assert_eq!(create_dav_folder(&c, "ä").unwrap_err().0, "folderName");
    c.path.clear();
    c.provider = Kind::Ftp;
    assert!(create_dav_folder(&c, "Notes").is_err());
}

pub(crate) fn exercise_dav(agent: ureq::Agent, base: &str, user: &str, password: &str) {
    for kind in [Kind::Nextcloud, Kind::Webdav] {
        let mut c = config(kind, base);
        if kind == Kind::Webdav {
            c.server.push_str("dav/");
        }
        c.user = user.to_owned();
        c.password = password.to_owned();
        c.path = ".App".into();
        let mut destination = dav::Dav::new(&c).unwrap();
        destination.agent = agent.clone();
        destination.create_folder("Bücher + 50%").unwrap();
        assert_eq!(
            destination.create_folder("Bücher + 50%").unwrap_err().0,
            "folderExists"
        );
        assert_eq!(
            destination.create_folder("Forbidden").unwrap_err().0,
            "folderDenied"
        );
        c.path = "Missing".into();
        let mut missing = dav::Dav::new(&c).unwrap();
        missing.agent = agent.clone();
        assert_eq!(
            missing.create_folder("Child").unwrap_err().0,
            "networkFolder"
        );
        c.path.clear();
        let mut client = dav::Dav::new(&c).unwrap();
        client.agent = agent.clone();
        let entries = client.list(&client.root()).unwrap();
        assert_eq!(entries[0].name, "Bücher #1");
        assert!(entries[0].directory);
        assert!(entries[0].locator.ends_with("B%C3%BCcher%20%231/"));
        assert_eq!(
            client.directory("Bücher #1/").unwrap().unwrap(),
            entries[0].locator
        );
        assert!(client.directory("../").is_err());
        let mut data = Vec::new();
        let mut remaining = 100;
        client
            .fetch(
                &entries[1].locator,
                &mut Transfer::new(&mut data, &|| false, &mut remaining, -1).unwrap(),
            )
            .unwrap();
        assert_eq!(data, b"The last boat left the jetty.");
        assert!(client.list("https://elsewhere.invalid/").is_err());
        assert!(client.range(&entries[1], 0, &mut [0; 2]).is_err());
        let expected = crate::formats::thumbnail(include_bytes!("../../icons/32x32.png")).unwrap();
        let preview = client.server_preview(&entries[2]).unwrap();
        assert_eq!(preview.is_some(), kind == Kind::Nextcloud);
        let jpeg = super::preview::thumbnail(&mut client, &entries[2], None, "EPUB")
            .unwrap()
            .unwrap();
        assert_eq!(jpeg, expected);
    }
}

#[test]
fn dav_checks_require_a_secure_authority_before_access() {
    for kind in [Kind::Nextcloud, Kind::Webdav] {
        let mut c = config(kind, "HTTP://cloud.invalid:8080");
        c.user = "demo".into();
        c.password = id();
        assert_eq!(browse(&Native, &c).unwrap_err().0, "networkHttps");
        for bad in [
            "https:/wrong.invalid",
            "https:///wrong.invalid",
            "ftp://wrong.invalid",
        ] {
            c.server = bad.into();
            assert!(c.open(&Native).is_err());
        }
        c.server = "HTTPS://cloud.invalid:8443/instance".into();
        c.path = "/40Bücher".into();
        let root = c.open(&Native).unwrap().root();
        assert!(root.starts_with("https://cloud.invalid:8443/instance/"));
        assert!(root.ends_with("/40B%C3%BCcher/"));
    }
}

#[test]
fn validate_addresses_names_and_limits() {
    for s in [
        "http://cloud.invalid",
        "https://user:pass@bad.invalid",
        "https://cloud.invalid/#part",
        "file:///books",
    ] {
        assert!(config(Kind::Webdav, s).open(&Native).is_err());
    }
    for path in ["..", "a/../b", "x\\y", "a/\r\nGET"] {
        let mut c = config(Kind::Webdav, "https://cloud.invalid");
        c.path = path.into();
        assert!(c.validate().is_err());
    }
    let mut ftp = config(Kind::Ftp, "ftp://127.0.0.1:1");
    assert!(ftp.validate().is_err());
    ftp.allow_plain_ftp = true;
    ftp.user = "user\r\nQUIT".into();
    assert!(ftp.validate().is_err());
    let mut data = Vec::new();
    let mut remaining = 5;
    let stopped = AtomicBool::new(false);
    let cancel = || stopped.load(Ordering::Relaxed);
    assert!(Transfer::new(&mut data, &cancel, &mut remaining, FILE_LIMIT as i64 + 1).is_err());
    let mut transfer = Transfer::new(&mut data, &cancel, &mut remaining, -1).unwrap();
    assert_eq!(
        transfer.receive(&b"123456"[..]).unwrap_err().0,
        "networkLimit"
    );
    stopped.store(true, Ordering::Relaxed);
    assert_eq!(transfer.receive(&b"1"[..]).unwrap_err().0, "cancelled");
    assert!(data.is_empty());
}

#[test]
fn passive_ftp_download_and_directory_listing() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let mut c = config(
        Kind::Ftp,
        &format!("ftp://{}", listener.local_addr().unwrap()),
    );
    c.allow_plain_ftp = true;
    let worker = std::thread::spawn(move || {
        let (mut socket, _) = listener.accept().unwrap();
        socket
            .set_read_timeout(Some(Duration::from_secs(8)))
            .unwrap();
        let commands = BufReader::new(socket.try_clone().unwrap());
        socket.write_all(b"220 Ready\r\n").unwrap();
        let mut data = None;
        let mut offset = 0;
        for line in commands.lines() {
            let line = line.unwrap();
            match line.as_str() {
                "USER anonymous" => socket.write_all(b"331 Password\r\n").unwrap(),
                "PASS anonymous@" => socket.write_all(b"230 OK\r\n").unwrap(),
                "TYPE I" => socket.write_all(b"200 OK\r\n").unwrap(),
                "REST 2" => {
                    offset = 2;
                    socket.write_all(b"350 Restart accepted\r\n").unwrap();
                }
                "PASV" => {
                    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
                    let port = listener.local_addr().unwrap().port();
                    // A private server may advertise an unusable host. Only its port is trusted.
                    write!(
                        socket,
                        "227 Passive (192,0,2,1,{},{})\r\n",
                        port / 256,
                        port % 256
                    )
                    .unwrap();
                    data = Some(listener);
                }
                "MLSD /" | "RETR /See.txt" => {
                    socket.write_all(b"150 Opening\r\n").unwrap();
                    let (mut channel, _) = data.take().unwrap().accept().unwrap();
                    if line.starts_with("MLSD") {
                        channel.write_all(b"Type=pdir; ..\r\nType=dir; New Books\r\nType=file;Size=5;Modify=20260101120000; See.txt\r\n").unwrap()
                    } else {
                        channel.write_all(&b"Water"[offset..]).unwrap()
                    }
                    drop(channel);
                    socket.write_all(b"226 Complete\r\n").unwrap();
                    if line.starts_with("RETR") && offset != 0 {
                        break;
                    }
                }
                _ => panic!("Unexpected FTP command"),
            }
        }
    });
    let mut ftp = c.open(&Native).unwrap();
    let list = ftp.list(&ftp.root()).unwrap();
    assert_eq!(list.len(), 2);
    assert_eq!(list[0].name, "New Books");
    assert!(list[0].directory);
    assert_eq!(list[1].size, 5);
    assert_ne!(list[1].stamp, 0);
    let mut data = Vec::new();
    let mut limit = 500;
    ftp.fetch(
        &list[1].locator,
        &mut Transfer::new(&mut data, &|| false, &mut limit, 5).unwrap(),
    )
    .unwrap();
    assert_eq!(data, b"Water");
    let mut tail = [0; 3];
    ftp.range(&list[1], 2, &mut tail).unwrap();
    assert_eq!(&tail, b"ter");
    worker.join().unwrap();
}

#[cfg(windows)]
#[test]
fn smb_system_source_survives_refresh_failures_and_disconnect() {
    use crate::{
        catalog::{Catalog, Mode, Request},
        database,
    };
    use std::{fs, io};
    struct Mapped {
        base: std::path::PathBuf,
        offline: AtomicBool,
        opens: std::sync::atomic::AtomicUsize,
        fail_once: std::sync::atomic::AtomicBool,
        large: AtomicBool,
        pause: AtomicBool,
        listing: AtomicBool,
    }
    impl Storage for Mapped {
        fn network(&self) -> String {
            "wired".to_string()
        }
        fn free_bytes(&self, _: &std::path::Path) -> io::Result<u64> {
            Ok(2 << 20)
        }
        fn vault(&self, seal: bool, data: &str) -> Result<String> {
            Native.vault(seal, data)
        }
        fn pick(&self, _: &str) -> io::Result<Vec<String>> {
            unreachable!()
        }
        fn list(&self, location: &str, dir: bool) -> io::Result<Vec<Entry>> {
            if self.pause.swap(false, Ordering::SeqCst) {
                self.listing.store(true, Ordering::SeqCst);
                let start = std::time::Instant::now();
                while self.listing.load(Ordering::SeqCst) {
                    assert!(start.elapsed().as_secs() < 10);
                    std::thread::sleep(std::time::Duration::from_millis(5));
                }
            }
            if self.offline.load(Ordering::Relaxed) {
                return Err(io::ErrorKind::PermissionDenied.into());
            }
            if self.large.load(Ordering::Relaxed) {
                let entry = |name: String, directory| Entry {
                    locator: name.clone(),
                    name,
                    directory,
                    size: 0,
                    stamp: 0,
                };
                return Ok(match location {
                    r"\\nas\Shelf" => ["last", "wide", "oversize"]
                        .map(|s| entry(s.into(), true))
                        .into(),
                    "wide" => (0..50_000)
                        .map(|i| entry(format!("{i}.jpg"), false))
                        .collect(),
                    "oversize" => (0..=PAGE_LIMIT)
                        .map(|i| entry(format!("{i}.jpg"), false))
                        .collect(),
                    "last" => vec![entry("after.epub".into(), false)],
                    _ => unreachable!(),
                });
            }
            if location == r"\\nas\Shelf" {
                Native.list(self.base.to_str().unwrap(), dir)
            } else if location == r"\\nas\Shelf\Gedichte" {
                Native.list(self.base.join("Gedichte").to_str().unwrap(), dir)
            } else {
                assert!(std::path::Path::new(location).starts_with(&self.base));
                Native.list(location, dir)
            }
        }
        fn open(&self, location: &str) -> io::Result<fs::File> {
            assert!(std::path::Path::new(location).starts_with(&self.base));
            if self.fail_once.swap(false, Ordering::Relaxed) {
                return Err(io::ErrorKind::NotConnected.into());
            }
            self.opens.fetch_add(1, Ordering::Relaxed);
            if self.offline.load(Ordering::Relaxed) {
                return Err(io::ErrorKind::NotConnected.into());
            }
            Native.open(location)
        }
    }
    for s in [
        r"\\.\C:",
        r"\\?\UNC\other",
        r"\\user@host\foo",
        "smb://nas/../path",
        "smb://nas/Books/../Private",
        "file://host/a",
        "smb://nas/a:b",
    ] {
        assert!(config(Kind::Smb, s).open(&Native).is_err());
    }
    let temp = tempfile::tempdir().unwrap();
    assert_eq!(
        config(Kind::Smb, r"\\nas\Shelf\Gedichte")
            .open(&Native)
            .unwrap()
            .root(),
        r"\\nas\Shelf\Gedichte"
    );
    let storage = Mapped {
        base: temp.path().join("share"),
        offline: AtomicBool::new(false),
        opens: Default::default(),
        fail_once: Default::default(),
        large: AtomicBool::new(false),
        pause: AtomicBool::new(false),
        listing: AtomicBool::new(false),
    };
    let original = storage.base.join("Gedichte/Am Ufer.txt");
    fs::create_dir_all(original.parent().unwrap()).unwrap();
    let words = "Am Ufer trägt der Wind ein Blatt ins Schilf. ".repeat(20);
    fs::create_dir_all(storage.base.join("Gedichte/Empty")).unwrap();
    fs::write(&original, &words).unwrap();
    fs::write(storage.base.join("skip.jpg"), b"ignored").unwrap();
    let catalog = Catalog::new(temp.path().join("catalog.db"));
    let mut db = database::open(&catalog.path).unwrap();
    database::migrate(&mut db).unwrap();
    let op = |r| catalog.handle(&storage, r).unwrap();
    let config = || config(Kind::Smb, "smb://nas/Shelf");
    let saved = op(Request::SaveConnection {
        name: "My share".into(),
        config: Box::new(config()),
    });
    let key = saved.as_str().unwrap().to_string();
    let link = |path: &str| {
        Box::new(Input::Saved(Reference {
            connection: key.clone(),
            path: path.into(),
        }))
    };
    let profiles = op(Request::Connections);
    assert_eq!(profiles[0]["uses"], 0);
    assert_eq!(profiles[0]["canSync"], 0);
    assert!(!profiles.to_string().contains("nas"));
    assert!(
        catalog
            .handle(
                &storage,
                Request::BrowseNetwork {
                    config: link("../other")
                }
            )
            .is_err()
    );
    assert_eq!(
        op(Request::BrowseNetwork { config: link("") })["folders"],
        json!(["Gedichte"])
    );
    // A batch must keep saved connections relative and scope each scan to its child.
    for saved in [true, false] {
        let preview = op(Request::PreviewLibraries {
            source: crate::catalog::InitialSource::Network {
                name: "Display alias".into(),
                config: if saved {
                    link("")
                } else {
                    Box::new(Input::Direct(config()))
                },
            },
        });
        assert_eq!(preview["parent"], "Shelf");
        assert_eq!(preview["folders"], json!(["Gedichte"]));
        assert!(!preview.to_string().contains("nas"));
        let ids = op(Request::CreateLibraries {
            ticket: preview["ticket"].as_str().unwrap().into(),
            folders: vec!["Gedichte".into()],
            prefix: false,
        });
        let library = ids[0].as_str().unwrap().to_string();
        assert_eq!(op(Request::List)[0]["name"], "Gedichte");
        assert_eq!(
            op(Request::Connections)[0]["uses"],
            if saved { 1 } else { 0 }
        );
        let sealed: String = db
            .query_row("SELECT sealed FROM network_folders", [], |r| r.get(0))
            .unwrap();
        let data = storage.vault(false, &sealed).unwrap();
        assert!(data.contains("Gedichte"));
        assert_eq!(data.contains("smb://"), !saved);
        assert_eq!(
            op(Request::RefreshLibraries {
                libraries: vec![library.clone()],
                rescan: false,
            })["added"],
            1
        );
        op(Request::Remove { library });
    }
    assert_eq!(op(Request::Connections)[0]["uses"], 0);
    let first = op(Request::CreateWithSource {
        name: "First".into(),
        source: crate::catalog::InitialSource::Network {
            name: "Shelf".into(),
            config: link(""),
        },
    });
    let second = op(Request::Create {
        name: "Second".into(),
    });
    let library_id = first.as_str().unwrap().to_string();
    let sealed: String = db
        .query_row("SELECT sealed FROM network_folders", [], |r| r.get(0))
        .unwrap();
    let reference = storage.vault(false, &sealed).unwrap();
    assert!(!reference.contains("smb://"));
    assert!(reference.contains(&key));
    let second_id = second.as_str().unwrap().to_string();
    assert_eq!(
        op(Request::ConnectNetwork {
            library: second_id.clone(),
            name: "Other".into(),
            config: link("Gedichte")
        })["added"],
        1
    );
    let folder = op(Request::Books {
        library: second_id.clone(),
    });
    assert_eq!(
        folder["items"][0]["files"][0]["locations"][0]["relative"],
        ""
    );
    op(Request::RenameConnection {
        id: key.clone(),
        name: "Home".into(),
    });
    assert_eq!(op(Request::Connections)[0]["uses"], 2);
    assert_eq!(
        op(Request::Scan {
            library: library_id.clone(),
            mode: Mode::Refresh
        })["added"],
        1
    );
    assert_eq!(storage.opens.load(Ordering::Relaxed), 0);
    let remove = || Request::RemoveConnection { id: key.clone() };
    assert_eq!(
        catalog.handle(&storage, remove()).unwrap_err().0,
        "connectionInUse"
    );
    let source = op(Request::List)[0]["network"][0]["id"]
        .as_str()
        .unwrap()
        .to_string();
    op(Request::DisconnectNetwork {
        library: library_id.clone(),
        source,
    });
    assert_eq!(op(Request::Connections)[0]["uses"], 1);
    op(Request::Remove {
        library: library_id,
    });
    op(Request::Remove { library: second_id });
    op(remove());
    assert_eq!(op(Request::Connections), json!([]));
    assert_eq!(
        catalog
            .handle(&storage, Request::BrowseNetwork { config: link("") })
            .unwrap_err()
            .0,
        "connectionMissing"
    );
    let preview = browse(&storage, &config()).unwrap();
    assert_eq!(preview["folders"], json!(["Gedichte"]));
    let create = || Request::CreateWithSource {
        name: "A".into(),
        source: crate::catalog::InitialSource::Network {
            name: "Share".into(),
            config: Box::new(Input::Direct(config())),
        },
    };
    storage.offline.store(true, Ordering::Relaxed);
    assert!(catalog.handle(&storage, create()).is_err());
    assert_eq!(op(Request::List), json!([]));
    storage.offline.store(false, Ordering::Relaxed);
    let library = op(create()).as_str().unwrap().to_string();
    let connect = || Request::ConnectNetwork {
        library: library.clone(),
        name: "Share".into(),
        config: Box::new(Input::Direct(config())),
    };
    let report = op(Request::Scan {
        library: library.clone(),
        mode: Mode::Refresh,
    });
    assert_eq!(report["added"], 1);
    assert_eq!(report["unsupported"], 1);
    assert!(matches!(
        catalog.handle(&storage, connect()),
        Err(Failure("networkDuplicate"))
    ));
    let list = op(Request::List);
    let source = list[0]["network"][0]["id"].as_str().unwrap().to_owned();
    assert!(!list.to_string().contains("nas"));
    let stored: String = db
        .query_row("SELECT sealed FROM network_folders", [], |r| r.get(0))
        .unwrap();
    assert!(!stored.contains("smb://"));
    assert!(load(&db, &storage, "different", &source).is_err());
    let refresh = || {
        op(Request::Scan {
            library: library.clone(),
            mode: Mode::Refresh,
        })
    };
    let rescan = || {
        op(Request::Scan {
            library: library.clone(),
            mode: Mode::Rescan,
        })
    };
    assert_eq!(op(Request::List)[0]["hasSources"], 1);
    let startup = op(Request::Scan {
        library: library.clone(),
        mode: Mode::Startup,
    });
    assert_eq!(startup["unchanged"], 1);
    assert_eq!(refresh()["unchanged"], 1);
    assert_eq!(rescan()["reloaded"], 0);
    assert_eq!(storage.opens.load(Ordering::Relaxed), 0);
    assert!(!catalog.network_cache().exists());
    let books = op(Request::Books {
        library: library.clone(),
    });
    assert_eq!(books["roots"][0]["id"], source);
    assert_eq!(books["roots"][0]["network"], 1);
    assert_eq!(
        books["roots"][0]["paths"],
        json!(["Gedichte/", "Gedichte/Empty/"])
    );
    let item = &books["items"][0];
    let home = op(Request::Home);
    assert_eq!(home["added"][0]["remoteFile"], item["preferred"]);
    assert!(!home.to_string().contains("remote:"));
    assert_eq!(storage.opens.load(Ordering::Relaxed), 0);
    assert_eq!(item["files"][0]["locations"][0]["relative"], "Gedichte/");
    policy::pin(&db, &source, "Gedichte/", true).unwrap();
    assert_eq!(op(Request::OfflinePlan)[0]["book"], item["id"]);
    assert_eq!(op(Request::OfflineState)["pins"][0]["folder"], "Gedichte/");
    policy::pin(&db, &source, "Gedichte/", false).unwrap();
    assert_eq!(op(Request::OfflinePlan), json!([]));
    assert_eq!(item["title"], "Am Ufer");
    assert_eq!(item["files"][0]["locations"][0]["remote"], 1);
    let book = item["id"].as_str().unwrap().to_string();
    let file = item["preferred"].as_str().unwrap().to_string();
    let open =
        || crate::reader::Reader::default().open(&catalog, &storage, book.clone(), file.clone(), 0);
    storage.offline.store(true, Ordering::Relaxed);
    assert_eq!(open().unwrap_err(), "networkSmb");
    storage.offline.store(false, Ordering::Relaxed);
    // The oversized folder comes first in the LIFO walk. Index later
    // siblings even beyond 50,000 entries, preserving the previous snapshot.
    storage.large.store(true, Ordering::Relaxed);
    let partial = refresh();
    storage.large.store(false, Ordering::Relaxed);
    assert_eq!(partial["networkError"], "networkLimit");
    assert_eq!(partial["failed"], 1);
    assert_eq!(partial["visited"], 50_001);
    assert_eq!(partial["added"], 1);
    assert_eq!(op(Request::List)[0]["bookCount"], 2);
    assert_eq!(refresh()["unchanged"], 1);
    assert_eq!(op(Request::List)[0]["bookCount"], 1);

    // Editing the shelf and creating a source must leave the running scan intact.
    std::thread::scope(|scope| {
        storage.pause.store(true, Ordering::SeqCst);
        let worker = scope.spawn(refresh);
        let start = std::time::Instant::now();
        while !storage.listing.load(Ordering::SeqCst) {
            assert!(start.elapsed().as_secs() < 10);
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        let browse = catalog.handle(
            &storage,
            Request::BrowseNetwork {
                config: Box::new(Input::Direct(config())),
            },
        );
        let new = catalog.handle(
            &storage,
            Request::CreateWithSource {
                name: "Second".into(),
                source: crate::catalog::InitialSource::Network {
                    name: "Second share".into(),
                    config: Box::new(Input::Direct(config())),
                },
            },
        );
        let edit = catalog.handle(
            &storage,
            Request::Configure {
                library: library.clone(),
                name: "Renamed".into(),
                recursive: true,
                copy: false,
                evict_finished: false,
                refresh_on_start: true,
                folder_view: true,
                root_pins: Default::default(),
            },
        );
        let favorite = catalog.handle(
            &storage,
            Request::Favorite {
                books: vec![book.clone()],
                enabled: true,
            },
        );
        let status = op(Request::Status);
        let blocked = catalog.handle(
            &storage,
            Request::Remove {
                library: library.clone(),
            },
        );
        storage.listing.store(false, Ordering::SeqCst);
        assert_eq!(worker.join().unwrap()["unchanged"], 1);
        edit.unwrap();
        favorite.unwrap();
        assert_eq!(op(Request::List)[0]["name"], "Renamed");
        let rows = op(Request::Books {
            library: library.clone(),
        });
        assert_eq!(rows["items"][0]["favorite"], 1);
        assert_eq!(browse.unwrap()["folders"], json!(["Gedichte"]));
        assert_eq!(status["busy"], true);
        assert!(matches!(blocked, Err(Failure("busy"))));
        op(Request::Remove {
            library: new.unwrap().as_str().unwrap().into(),
        });
    });
    // Slow provider I/O during startup must not block opening an uncached book.
    std::thread::scope(|scope| {
        storage.pause.store(true, Ordering::SeqCst);
        let worker = scope.spawn(|| {
            op(Request::Scan {
                library: library.clone(),
                mode: Mode::Startup,
            })
        });
        let start = std::time::Instant::now();
        while !storage.listing.load(Ordering::SeqCst) {
            assert!(start.elapsed().as_secs() < 10);
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        let result = open();
        op(Request::CancelStartup);
        storage.listing.store(false, Ordering::SeqCst);
        assert_eq!(worker.join().unwrap()["cancelled"], true);
        assert_eq!(result.unwrap()["format"], "TXT");
    });
    let fp: String = db
        .query_row("SELECT fingerprint FROM files", [], |r| r.get(0))
        .unwrap();
    let path = catalog.network_cache().join(&fp);
    assert_eq!(fs::read_to_string(&path).unwrap(), words);
    assert!(op(Request::Home)["added"][0]["remoteFile"].is_null());
    assert_eq!(storage.opens.load(Ordering::Relaxed), 1);
    assert_eq!(refresh()["unchanged"], 1);
    storage.offline.store(true, Ordering::Relaxed);
    assert!(open().is_ok());
    crate::activity::sample()
        .persist(
            &mut db,
            &book,
            &file,
            &crate::reader::Anchor {
                key: "0".into(),
                offset: 12,
                ratio: 0.4,
            },
            0.4,
        )
        .unwrap();
    let finish = || {
        crate::activity::apply(
            &catalog,
            crate::activity::Request::Status {
                book: book.clone(),
                status: "finished".into(),
            },
        )
        .unwrap()
    };
    finish();
    assert!(path.exists());
    let configure = |id: &str, enabled| Request::Configure {
        name: "A".into(),
        library: library.clone(),
        recursive: true,
        copy: false,
        refresh_on_start: true,
        evict_finished: true,
        folder_view: false,
        root_pins: [(id.to_owned(), enabled)].into(),
    };
    assert!(
        catalog
            .handle(&storage, configure("unknown", true))
            .is_err()
    );
    assert_eq!(op(Request::List)[0]["evictFinished"], 0);
    let pinned = op(configure(&source, true));
    assert_eq!(pinned["pins"][0]["source"], source);
    assert_eq!(pinned["pins"][0]["folder"], "");
    assert_eq!(op(Request::List)[0]["evictFinished"], 1);
    finish();
    assert!(path.exists());
    assert_eq!(op(Request::OfflinePlan), json!([]));
    let mut policy = policy::Policy::default();
    policy.days = 1;
    policy.save(&db).unwrap();
    db.execute("UPDATE cache_usage SET accessed=0", []).unwrap();
    op(Request::CleanOffline);
    assert!(path.exists());
    assert_eq!(op(configure(&source, false))["pins"], json!([]));
    op(Request::CleanOffline);
    assert!(!path.exists());
    policy::Policy::default().save(&db).unwrap();
    storage.offline.store(false, Ordering::Relaxed);
    open().unwrap();
    assert_eq!(storage.opens.load(Ordering::Relaxed), 2);
    storage.offline.store(true, Ordering::Relaxed);
    finish();
    assert!(!path.exists());
    assert!(original.is_file());
    assert_eq!(open().unwrap_err(), "networkSmb");
    storage.offline.store(false, Ordering::Relaxed);
    let download = || {
        op(Request::CacheFiles {
            library: library.clone(),
            files: vec![cache::offline::Selection {
                book: book.clone(),
                file: file.clone(),
            }],
        })
    };
    // Cancellation while resolving the directory cannot publish a partial file.
    std::thread::scope(|scope| {
        storage.pause.store(true, Ordering::SeqCst);
        let worker = scope.spawn(download);
        let start = std::time::Instant::now();
        while !storage.listing.load(Ordering::SeqCst) {
            assert!(start.elapsed().as_secs() < 10);
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        let status = op(Request::Status);
        op(Request::Cancel);
        storage.listing.store(false, Ordering::SeqCst);
        assert_eq!(worker.join().unwrap()["cancelled"], true);
        assert_eq!(status["downloadTotal"], 1);
    });
    assert!(!path.exists());
    let wifi: super::policy::Policy = serde_json::from_str(r#"{"wifi":true}"#).unwrap();
    assert_eq!(wifi.check(&storage, &path, 0).unwrap_err().0, "wifiOnly");
    let reserve: super::policy::Policy = serde_json::from_str(r#"{"reserve":1}"#).unwrap();
    reserve.check(&storage, &path, 1 << 20).unwrap();
    assert_eq!(
        reserve.check(&storage, &path, (1 << 20) + 1).unwrap_err().0,
        "freeSpace"
    );
    storage.fail_once.store(true, Ordering::Relaxed);
    let retried = download();
    assert_eq!(retried["added"], 1);
    assert_eq!(retried["retries"], 1);
    assert!(retried["received"].as_u64().unwrap() > 0);
    storage.offline.store(true, Ordering::Relaxed);
    assert_eq!(download()["unchanged"], 1);
    assert_eq!(open().unwrap()["anchor"]["offset"], 12);
    storage.offline.store(false, Ordering::Relaxed);
    assert_eq!(storage.opens.load(Ordering::Relaxed), 3);
    fs::write(storage.base.join("duplicate.txt"), &words).unwrap();
    assert_eq!(refresh()["added"], 1);
    assert_eq!(storage.opens.load(Ordering::Relaxed), 3);
    // Two separately indexed paths may resolve to the same content. Finishing
    // one must leave the other path usable offline.
    let duplicate = op(Request::Books {
        library: library.clone(),
    });
    let duplicate = duplicate["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|b| b["title"] == "duplicate")
        .unwrap();
    let another = || {
        crate::reader::Reader::default().open(
            &catalog,
            &storage,
            duplicate["id"].as_str().unwrap().into(),
            duplicate["preferred"].as_str().unwrap().into(),
            0,
        )
    };
    let duplicate_file = || cache::offline::Selection {
        book: duplicate["id"].as_str().unwrap().into(),
        file: duplicate["preferred"].as_str().unwrap().into(),
    };
    let report = op(Request::CacheFiles {
        library: library.clone(),
        files: vec![
            cache::offline::Selection {
                book: book.clone(),
                file: duplicate_file().file,
            },
            duplicate_file(),
            duplicate_file(),
        ],
    });
    assert_eq!(report["visited"], 3);
    assert_eq!(report["failed"], 1);
    assert_eq!(report["added"], 1);
    assert_eq!(report["unchanged"], 1);
    assert_eq!(storage.opens.load(Ordering::Relaxed), 4);
    assert!(
        db.query_row(
            "SELECT NOT EXISTS(SELECT 1 FROM reading_progress WHERE book=?)",
            [duplicate_file().book],
            |r| r.get::<_, bool>(0)
        )
        .unwrap()
    );
    assert!(another().is_ok());
    finish();
    assert!(path.exists());
    storage.offline.store(true, Ordering::Relaxed);
    assert!(another().is_ok());
    storage.offline.store(false, Ordering::Relaxed);
    assert!(open().is_ok());
    // Reading a cover must not create a book download, even for an archive.
    let comic = storage.base.join("Comic.cbz");
    let icon = include_bytes!("../../icons/32x32.png");
    {
        let mut zip = zip::ZipWriter::new(fs::File::create(&comic).unwrap());
        let opts = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Stored);
        zip.start_file("01.png", opts).unwrap();
        zip.write_all(icon).unwrap();
        zip.start_file("02.png", opts).unwrap();
        zip.write_all(&vec![0; 256 * 1024]).unwrap();
        zip.finish().unwrap();
    }
    assert_eq!(refresh()["added"], 1);
    let list = || {
        op(Request::Books {
            library: library.clone(),
        })
    };
    let online = || {
        list()["items"]
            .as_array()
            .unwrap()
            .iter()
            .find(|b| b["title"] == "Comic")
            .unwrap()
            .clone()
    };
    let item = online();
    let book = item["id"].as_str().unwrap();
    let file = item["preferred"].as_str().unwrap();
    let preview = || {
        op(Request::NetworkCover {
            book: book.into(),
            file: file.into(),
        })
    };
    assert!(item["cover"].is_null());
    let image = preview();
    assert!(
        image
            .as_str()
            .unwrap()
            .starts_with("data:image/jpeg;base64,")
    );
    assert!(online()["cover"].is_string());
    let locations = online()["files"][0]["locations"].clone();
    assert_eq!(locations.as_array().unwrap().len(), 1);
    assert_eq!(locations[0]["remote"], 1);
    assert!(
        db.query_row(
            "SELECT fingerprint LIKE 'pending:%' FROM files WHERE id=?",
            [file],
            |r| r.get::<_, bool>(0)
        )
        .unwrap()
    );
    assert_eq!(fs::read_dir(catalog.network_cache()).unwrap().count(), 1);
    storage.offline.store(true, Ordering::Relaxed);
    assert_eq!(preview(), image);
    storage.offline.store(false, Ordering::Relaxed);
    fs::write(&comic, b"replacement").unwrap();
    refresh();
    assert!(online()["cover"].is_null());
    fs::write(storage.base.join("cover.png"), icon).unwrap();
    assert!(preview().is_null()); // ambiguous generic sidecar in a multi-book folder
    fs::write(storage.base.join("Comic.cbz.png"), icon).unwrap();
    assert_eq!(preview(), image);
    let sidecar = storage.base.join("Comic.cbz.png");
    fs::write(&sidecar, include_bytes!("../../icons/128x128.png")).unwrap();
    assert_eq!(refresh()["reloaded"], 0);
    assert_eq!(preview(), image);
    assert_eq!(rescan()["reloaded"], 1);
    let updated = preview();
    assert!(updated.is_string());
    assert_ne!(updated, image);
    fs::write(&sidecar, b"broken image").unwrap();
    assert_eq!(rescan()["artwork"], 1);
    assert_eq!(preview(), updated);
    assert_eq!(online()["files"][0]["locations"][0]["remote"], 1);
    assert_eq!(fs::read_dir(catalog.network_cache()).unwrap().count(), 1);
    fs::remove_file(comic).unwrap();
    refresh();
    assert_eq!(list()["items"].as_array().unwrap().len(), 2);

    // A cached text book still relies on its companion image for a cover.
    let jacket = storage.base.join("duplicate.txt.png");
    let text_preview = || {
        op(Request::NetworkCover {
            book: duplicate["id"].as_str().unwrap().into(),
            file: duplicate["preferred"].as_str().unwrap().into(),
        })
    };
    fs::write(&jacket, icon).unwrap();
    assert_eq!(text_preview(), image);
    fs::write(&jacket, include_bytes!("../../icons/128x128.png")).unwrap();
    assert_eq!(rescan()["reloaded"], 1);
    assert_eq!(text_preview(), updated);

    fs::write(storage.base.join("broken.epub"), "not a book").unwrap();
    assert_eq!(refresh()["added"], 1);
    let shelf = op(Request::Books {
        library: library.clone(),
    });
    let broken = &shelf["items"][0];
    let invalid = op(Request::CacheFiles {
        library: library.clone(),
        files: vec![cache::offline::Selection {
            book: broken["id"].as_str().unwrap().into(),
            file: broken["preferred"].as_str().unwrap().into(),
        }],
    });
    assert_eq!(invalid["failed"], 1);
    assert_eq!(invalid["added"], 0);
    assert!(
        crate::reader::Reader::default()
            .open(
                &catalog,
                &storage,
                broken["id"].as_str().unwrap().into(),
                broken["preferred"].as_str().unwrap().into(),
                0
            )
            .is_err()
    );
    assert_eq!(fs::read_dir(catalog.network_cache()).unwrap().count(), 1);
    storage.offline.store(true, Ordering::Relaxed);
    let failed = refresh();
    assert_eq!(failed["networkError"], "networkSmb");
    assert_eq!(failed["missing"], 0);
    op(Request::DisconnectNetwork {
        library: library.clone(),
        source,
    });
    assert_eq!(op(Request::List)[0]["network"], json!([]));
    finish();
    assert!(open().is_ok());
    assert_eq!(refresh()["failed"], 0);
    let books = op(Request::Books {
        library: library.clone(),
    });
    assert_eq!(books["items"].as_array().unwrap().len(), 2);
    assert_eq!(books["items"][0]["files"][0]["locations"][0]["managed"], 1);
    assert_eq!(
        fs::read_to_string(catalog.network_cache().join(fp)).unwrap(),
        words
    );
    assert!(original.is_file());
    assert_eq!(
        db.query_row("SELECT count(*) FROM network_folders", [], |r| r
            .get::<_, i64>(0))
            .unwrap(),
        0
    );
}

/// Use STRIGIS_SCAN_PROFILE=1 to replay a large directory with no network latency.
#[cfg(windows)]
#[test]
fn scan_profile_network() {
    use crate::{
        catalog::{Catalog, InitialSource, Mode, Request},
        database,
    };
    use std::{fs::File, io};
    struct Shelf(usize);
    impl Storage for Shelf {
        fn vault(&self, seal: bool, data: &str) -> Result<String> {
            Native.vault(seal, data)
        }
        fn pick(&self, _: &str) -> io::Result<Vec<String>> {
            unreachable!()
        }
        fn open(&self, _: &str) -> io::Result<File> {
            panic!("scan fetched an unseen file")
        }
        fn list(&self, _: &str, _: bool) -> io::Result<Vec<Entry>> {
            Ok((0..self.0)
                .map(|i| Entry {
                    locator: format!("item-{i}"),
                    name: format!("Book {i}.epub"),
                    directory: false,
                    size: 4096,
                    stamp: 1,
                })
                .collect())
        }
    }
    let count = if std::env::var_os("STRIGIS_SCAN_PROFILE").is_some() {
        15489
    } else {
        321
    };
    let temp = tempfile::tempdir().unwrap();
    let state = Catalog::new(temp.path().join("catalog.db"));
    let mut db = database::open(&state.path).unwrap();
    db.pragma_update(None, "journal_mode", "WAL").unwrap();
    database::migrate(&mut db).unwrap();
    let op = |r| state.handle(&Shelf(count), r).unwrap();
    let library = op(Request::CreateWithSource {
        name: "Books".into(),
        source: InitialSource::Network {
            name: "Shelf".into(),
            config: Box::new(Input::Direct(config(Kind::Smb, "smb://nas/Shelf"))),
        },
    })
    .as_str()
    .unwrap()
    .to_string();
    for (mode, metric) in [
        (Mode::Refresh, "added"),
        (Mode::Refresh, "unchanged"),
        (Mode::Rescan, "unchanged"),
    ] {
        let start = Instant::now();
        let stats = op(Request::Scan {
            library: library.clone(),
            mode,
        });
        eprintln!("network {count} {metric}: {:?}", start.elapsed());
        assert_eq!(stats[metric], count);
        assert_eq!(stats["visited"], count);
        assert_eq!(stats["failed"], 0);
        assert_eq!(stats["missing"], 0);
    }

    // A failed batch must not publish uncommitted progress or reconcile
    // unvisited paths. Retrying should find every original record.
    let old: String = db
        .query_row(
            "SELECT generation FROM file_references LIMIT 1",
            [],
            |row| row.get(0),
        )
        .unwrap();
    db.execute_batch(
        "CREATE TRIGGER stop_batch BEFORE UPDATE ON file_references
        WHEN NEW.name='Book 150.epub' BEGIN SELECT RAISE(ABORT,'test'); END;",
    )
    .unwrap();
    let refresh = || Request::Scan {
        library: library.clone(),
        mode: Mode::Refresh,
    };
    assert_eq!(
        state.handle(&Shelf(count), refresh()).unwrap_err().0,
        "database"
    );
    let committed: i64 = db
        .query_row(
            "SELECT count(*) FROM file_references WHERE generation<>?",
            [old],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(committed, 128);
    assert_eq!(op(Request::Status)["unchanged"], committed);
    db.execute_batch("DROP TRIGGER stop_batch").unwrap();
    assert_eq!(op(refresh())["unchanged"], count);
}

#[test]
fn scan_cover_lookup_preserves_priority_and_fallback() {
    let entries = [
        "Cover.JPG",
        "A.epub",
        "A.png",
        "A.gif",
        "A.epub.jpg",
        "B.pdf",
    ]
    .map(|name| Entry {
        locator: name.into(),
        name: name.into(),
        directory: false,
        size: 1,
        stamp: 1,
    });
    let mut lookup = cache::Sidecars::new(&entries);
    assert_eq!(lookup.find("A.epub").unwrap().name, "A.epub.jpg");
    assert!(lookup.find("B.pdf").is_none());
    assert_eq!(
        cache::Sidecars::new(&entries[..4])
            .find("A.epub")
            .unwrap()
            .name,
        "A.png"
    );
    assert_eq!(
        cache::Sidecars::new(&entries[..2])
            .find("A.epub")
            .unwrap()
            .name,
        "Cover.JPG"
    );
}
