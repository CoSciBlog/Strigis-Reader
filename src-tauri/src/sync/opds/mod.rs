mod feed;
mod index;
#[cfg(test)]
mod tests;

use super::*;
use base64::prelude::*;
use std::{
    collections::HashMap,
    io::{Read, Write},
    sync::atomic::AtomicU64,
};
use url::Url;

const MIB: u64 = 1024 * 1024;
#[derive(Clone)]
enum Kind {
    Feed,
    Search,
    Cover,
    Book(&'static str, String),
}
#[derive(Default)]
struct Session {
    catalog: String,
    targets: HashMap<String, (Url, Kind)>,
}
fn checked(url: Url) -> Result<Url> {
    require(
        url.scheme() == "https"
            && url.has_host()
            && url.username().is_empty()
            && url.password().is_none()
            && url.fragment().is_none()
            && url.as_str().len() <= 4096,
        "url",
    )?;
    Ok(url)
}
fn resolve(base: &Url, input: &str) -> Result<Url> {
    require(
        !input.trim().is_empty()
            && input.len() <= 4096
            && !input.contains('\\')
            && !input.chars().any(char::is_control),
        "url",
    )?;
    let link = checked(base.join(input).map_err(|_| "url")?)?;
    require(base.origin() == link.origin(), "url")?;
    Ok(link)
}
fn template(base: &Url, input: &str) -> Result<Url> {
    let s = input
        .replace("{?query}", "?query={query}")
        .replace("{&query}", "&query={query}")
        .replace("{?searchTerms}", "?searchTerms={searchTerms}");
    let s = s
        .replace("{searchTerms}", "STRIGISQUERY")
        .replace("{query}", "STRIGISQUERY");
    require(!s.contains(['{', '}']), "unsupported")?;
    resolve(base, &s)
}
fn query_url(url: &Url, q: &str) -> Result<Url> {
    require(
        !q.trim().is_empty() && q.len() <= 512 && url.as_str().contains("STRIGISQUERY"),
        "invalid",
    )?;
    let term: String = url::form_urlencoded::byte_serialize(q.trim().as_bytes()).collect();
    resolve(
        url,
        &url.as_str()
            .replace("STRIGISQUERY", &term.replace('+', "%20")),
    )
}
impl Session {
    fn register(&mut self, base: &Url, href: &str, kind: Kind) -> Option<String> {
        if self.targets.len() >= 4096 {
            return None;
        }
        let url = if matches!(kind, Kind::Search) {
            template(base, href)
        } else {
            resolve(base, href)
        }
        .ok()?;
        let key = id();
        self.targets.insert(key.clone(), (url, kind));
        Some(key)
    }
}
#[derive(Default)]
pub struct Client {
    pub(crate) guard: Mutex<()>,
    session: Mutex<Session>,
    cancel: AtomicBool,
    received: AtomicU64,
    total: AtomicU64,
}
#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", deny_unknown_fields)]
pub enum Request {
    List,
    Index {
        catalog: String,
    },
    OfflineSearch {
        catalog: String,
        query: String,
        offset: usize,
    },
    ClearIndex {
        catalog: String,
    },
    Save {
        name: String,
        server: String,
        user: String,
        password: String,
    },
    Remove {
        catalog: String,
    },
    Browse {
        catalog: String,
        token: String,
        query: String,
    },
    Cover {
        catalog: String,
        token: String,
    },
    Download {
        catalog: String,
        token: String,
        library: String,
    },
    Status,
    Cancel,
}
#[derive(Serialize, Deserialize)]
struct Auth {
    user: String,
    password: String,
    endpoint: String,
}
fn add(
    db: &Connection,
    name: &str,
    server: &str,
    user: String,
    password: String,
    seal: impl FnOnce(&str) -> Result<String>,
) -> Result<Value> {
    let url = checked(Url::parse(server).map_err(|_| "url")?)?;
    require(
        url.query().is_none()
            && !server.contains(['@', '\\'])
            && !name.trim().is_empty()
            && name.len() <= 200,
        "url",
    )?;
    require(
        user.is_empty() == password.is_empty()
            && !user.contains([':', '\n', '\r'])
            && user.len() <= 512
            && password.len() <= 4096,
        "credentials",
    )?;
    let endpoint = url.to_string();
    let sealed = if user.is_empty() {
        String::new()
    } else {
        seal(
            &json!(Auth {
                user,
                password,
                endpoint: endpoint.clone()
            })
            .to_string(),
        )?
    };
    let catalog = id();
    db.execute(
        "INSERT INTO feeds VALUES(?,?,?,?)",
        params![catalog, name.trim(), endpoint, sealed],
    )
    .db()?;
    Ok(json!(catalog))
}
fn list(db: &Connection) -> Result<Value> {
    let text:String=db.query_row("SELECT json_group_array(json_object('id',id,'name',label,'server',endpoint,'private',sealed!='','indexed',(SELECT count(*) FROM offline_titles WHERE feed=feeds.id)) ORDER BY rowid) FROM feeds",[],|r|r.get(0)).db()?;
    parse(&text)
}
struct ConnectionInfo {
    root: Url,
    agent: ureq::Agent,
    auth: Option<Auth>,
}
impl ConnectionInfo {
    fn get(&self, url: &Url) -> Result<ureq::http::Response<ureq::Body>> {
        crate::diagnostics::journal::capture("trace", "network.started");
        require(
            url.origin() == self.root.origin() && url.scheme() == "https",
            "url",
        )?;
        let mut req = self.agent.get(url.as_str()).header(
            "Accept",
            "application/opds+json, application/atom+xml, */*;q=0.8",
        );
        if let Some(auth) = &self.auth {
            require(auth.endpoint == self.root.as_str(), "vault")?;
            req = req.header(
                "Authorization",
                format!(
                    "Basic {}",
                    BASE64_STANDARD.encode(format!("{}:{}", auth.user, auth.password))
                ),
            );
        }
        let response = req.call().map_err(|e| match e {
            ureq::Error::Rustls(_) | ureq::Error::Tls(_) => "certificate",
            ureq::Error::Io(err) if err.get_ref().is_some_and(|e| e.is::<rustls::Error>()) => {
                "certificate"
            }
            ureq::Error::Timeout(_) => "timeout",
            _ => "network",
        })?;
        match response.status().as_u16() {
            200 => Ok(response),
            401 | 403 => Err("auth"),
            _ => Err("http"),
        }
    }
    fn bytes(&self, url: &Url, limit: u64) -> Result<Vec<u8>> {
        let mut v = Vec::new();
        self.get(url)?
            .body_mut()
            .as_reader()
            .take(limit + 1)
            .read_to_end(&mut v)
            .map_err(|_| "network")?;
        require(v.len() as u64 <= limit, "limit")?;
        Ok(v)
    }
}
impl Client {
    fn check(&self) -> Result<()> {
        require(!self.cancel.load(Ordering::Acquire), "cancelled")
    }
    fn stream(
        &self,
        mut input: impl Read,
        out: &mut impl Write,
        limit: u64,
        expected: u64,
        mut monitor: impl FnMut(u64) -> Result<()>,
    ) -> Result<String> {
        require(expected <= limit, "limit")?;
        self.total.store(expected, Ordering::Relaxed);
        let mut hash = Sha256::new();
        let mut bytes = 0;
        let mut buf = [0; 65536];
        loop {
            self.check()?;
            let n = input.read(&mut buf).map_err(|_| "network")?;
            if n == 0 {
                break;
            }
            bytes += n as u64;
            require(bytes <= limit, "limit")?;
            monitor(n as u64)?;
            out.write_all(&buf[..n]).map_err(|_| "access")?;
            hash.update(&buf[..n]);
            self.received.store(bytes, Ordering::Relaxed);
        }
        self.check()?;
        require(bytes > 0 && (expected == 0 || bytes == expected), "invalid")?;
        Ok(hash.finalize().iter().map(|b| format!("{b:02x}")).collect())
    }
    fn download(
        &self,
        db: &mut Connection,
        cat: &Catalog,
        library: &str,
        mut res: ureq::http::Response<ureq::Body>,
        (format, title): (&str, &str),
        storage: &dyn crate::storage::Storage,
    ) -> Result<Value> {
        if let Some(header) = res.headers().get("content-type") {
            let mime = header
                .to_str()
                .map_err(|_| "invalid")?
                .split(';')
                .next()
                .unwrap_or("")
                .trim()
                .to_ascii_lowercase();
            require(
                !matches!(
                    mime.as_str(),
                    "text/html"
                        | "application/xhtml+xml"
                        | "application/json"
                        | "application/opds+json"
                        | "application/atom+xml"
                ),
                "invalid",
            )?;
        }
        let local: bool = db
            .query_row(
                "SELECT location='local' FROM storage_policy,libraries WHERE libraries.id=?",
                [library],
                |r| r.get(0),
            )
            .db()?;
        let dir = cat.downloads(local);
        crate::maintenance::ensure_private(&dir).map_err(|_| "access")?;
        let mut tmp = tempfile::Builder::new()
            .prefix(".strigis-")
            .rand_bytes(16)
            .suffix(".part")
            .tempfile_in(&dir)
            .map_err(|_| "access")?;
        let expected = res
            .headers()
            .get("content-length")
            .and_then(|v| v.to_str().ok()?.parse().ok())
            .unwrap_or_default();
        let limit = match format {
            "TXT" | "FB2" => 16,
            "MOBI" | "AZW3" => 24,
            "PDF" => 64,
            _ => 512,
        } * MIB;
        let policy = crate::network::policy::Policy::read(db).map_err(|e| e.0)?;
        policy.check(storage, &dir, expected).map_err(|e| e.0)?;
        let mut guard = policy.monitor(storage, &dir);
        let hash = self.stream(
            res.body_mut().as_reader(),
            &mut tmp,
            limit,
            expected,
            |bytes| guard(bytes).map_err(|e| e.0),
        )?;
        self.check()?;
        let book =
            crate::scan::downloaded(cat, db, library, tmp, (format, title), &hash, &self.cancel)
                .map_err(|err| err.0)?;
        Ok(json!(book))
    }
    fn handle(&self, app: &tauri::AppHandle, request: Request) -> Result<Value> {
        use self::Request::*;
        match request {
            Status => {
                return Ok(
                    json!({"received":self.received.load(Ordering::Relaxed),"total":self.total.load(Ordering::Relaxed)}),
                );
            }
            Cancel => {
                self.cancel.store(true, Ordering::Release);
                return Ok(Value::Null);
            }
            _ => (),
        }
        let cat = app.state::<Catalog>();
        let mut db = database::open(&cat.path).db()?;
        if matches!(request, List) {
            return list(&db);
        }
        if let OfflineSearch {
            catalog,
            query,
            offset,
        } = &request
        {
            return index::search(&db, catalog, query, *offset);
        }
        let _lock = self.guard.try_lock().map_err(|_| "busy")?;
        let _task = crate::diagnostics::performance::time("opds");
        crate::diagnostics::journal::capture("debug", "catalog.request");
        self.cancel.store(false, Ordering::Release);
        self.received.store(0, Ordering::Relaxed);
        self.total.store(0, Ordering::Relaxed);
        let mut session = self.session.lock().map_err(|_| "busy")?;
        let empty = String::new();
        let (catalog, token) = match &request {
            Index { catalog } => (catalog, &empty),
            ClearIndex { catalog } => {
                db.execute("DELETE FROM offline_titles WHERE feed=?", [catalog])
                    .db()?;
                return Ok(Value::Null);
            }
            Browse { catalog, token, .. }
            | Cover { catalog, token }
            | Download { catalog, token, .. } => (catalog, token),
            _ => {
                return match request {
                    Save {
                        name,
                        server,
                        user,
                        password,
                    } => add(&db, &name, &server, user, password, |v| {
                        platform::vault(app, true, v)
                    }),
                    Remove { catalog } => {
                        db.execute("DELETE FROM feeds WHERE id=?", [catalog]).db()?;
                        *session = Session::default();
                        Ok(Value::Null)
                    }
                    _ => Err("invalid"),
                };
            }
        };
        let (endpoint, sealed): (String, String) = db
            .query_row(
                "SELECT endpoint,sealed FROM feeds WHERE id=?",
                [catalog],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .db()?;
        let root = checked(Url::parse(&endpoint).map_err(|_| "url")?)?;
        let auth = if sealed.is_empty() {
            None
        } else {
            Some(parse(&platform::vault(app, false, &sealed)?)?)
        };
        let info = ConnectionInfo {
            agent: dav::agent(if matches!(request, Download { .. }) {
                180
            } else {
                30
            }),
            root,
            auth,
        };
        let storage = app.state::<crate::storage::Native>();
        if matches!(request, Index { .. } | Download { .. }) {
            let policy = crate::network::policy::Policy::read(&db).map_err(|e| e.0)?;
            policy
                .check(&*storage, cat.path.parent().ok_or("access")?, 0)
                .map_err(|e| e.0)?;
            if matches!(request, Index { .. }) {
                return index::build(
                    &mut db,
                    catalog,
                    &info.root,
                    |url| {
                        policy
                            .check(&*storage, cat.path.parent().ok_or("access")?, 0)
                            .map_err(|e| e.0)?;
                        info.bytes(url, 2 * MIB)
                    },
                    || self.check(),
                );
            }
        }
        let (url, kind) = if token.is_empty() && matches!(request, Browse { .. }) {
            *session = Session {
                catalog: catalog.clone(),
                ..Default::default()
            };
            (info.root.clone(), Kind::Feed)
        } else {
            require(session.catalog == *catalog, "changed")?;
            session.targets.get(token).cloned().ok_or("changed")?
        };
        match (kind, request) {
            (Kind::Book(format, title), Download { library, .. }) => self.download(
                &mut db,
                &cat,
                &library,
                info.get(&url)?,
                (format, &title),
                &*storage,
            ),
            (Kind::Cover, Cover { .. }) => {
                let jpg =
                    crate::formats::thumbnail(&info.bytes(&url, 4 * MIB)?).ok_or("invalid")?;
                Ok(json!(format!(
                    "data:image/jpeg;base64,{}",
                    BASE64_STANDARD.encode(jpg)
                )))
            }
            (kind @ (Kind::Search | Kind::Feed), Browse { query, .. }) => {
                let url = if matches!(kind, Kind::Search) {
                    let source = if url.as_str().contains("STRIGISQUERY") {
                        url
                    } else {
                        template(
                            &url,
                            &feed::search_template(&info.bytes(&url, 128 * 1024)?)?,
                        )?
                    };
                    query_url(&source, &query)?
                } else {
                    url
                };
                let data = info.bytes(&url, 2 * MIB)?;
                let page = feed::parse_feed(&data, &url, &mut session)?;
                require(session.targets.len() < 4096, "limit")?;
                Ok(json!(page))
            }
            _ => Err("invalid"),
        }
    }
}

#[tauri::command]
pub async fn opds(app: tauri::AppHandle, request: Request) -> Result<Value> {
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<Client>()
            .handle(&app, request)
            .inspect_err(|_| log("warn", "catalog.operation_failed"))
    })
    .await
    .map_err(|_| "database")?
}
#[cfg(test)]
pub(super) fn exercise_fixture(agent: ureq::Agent, base: &str, secret: &Secret) -> Result<()> {
    let root = Url::parse(base).unwrap().join("/opds").unwrap();
    let mut info = ConnectionInfo {
        agent,
        root: root.clone(),
        auth: None,
    };
    assert!(matches!(info.get(&root), Err("auth")));
    info.auth = Some(Auth {
        endpoint: root.to_string(),
        user: secret.user.clone(),
        password: secret.password.clone(),
    });
    assert!(matches!(
        info.get(&root.join("/redirect").unwrap()),
        Err("http")
    ));
    let mut session = Session::default();
    let page = json!(feed::parse_feed(
        &info.bytes(&root, MIB)?,
        &root,
        &mut session
    )?);
    let key = page["items"][0]["formats"][0]["token"].as_str().unwrap();
    let (link, Kind::Book(format, title)) = &session.targets[key] else {
        panic!()
    };
    let dir = tempfile::tempdir().unwrap();
    let cat = Catalog::new(dir.path().join("test.db"));
    let mut db = database::open(&cat.path).db()?;
    database::migrate(&mut db).db()?;
    db.execute("INSERT INTO libraries(id,name) VALUES('l','Shelf')", [])
        .db()?;
    Client::default().download(
        &mut db,
        &cat,
        "l",
        info.get(link)?,
        (format, title),
        &crate::storage::Native,
    )?;
    let uri: String = db
        .query_row("SELECT locator FROM file_references", [], |r| r.get(0))
        .db()?;
    assert!(
        std::fs::read_to_string(cat.downloaded(&uri).unwrap())
            .unwrap()
            .contains("quiet shore")
    );
    Ok(())
}
