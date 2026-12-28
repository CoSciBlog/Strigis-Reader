mod subfolders;

use crate::{
    database,
    formats::{self, Metadata},
    log, network,
    network::connections,
    scan::{self, Progress},
    storage::{Native, Storage},
};
use base64::prelude::*;
use rusqlite::{Connection, OptionalExtension, params};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    io::Read,
    path::PathBuf,
    sync::{
        Mutex, MutexGuard,
        atomic::{AtomicBool, Ordering},
    },
};
use tauri::Manager;

struct PickedFolder {
    ticket: String,
    uri: String,
    label: String,
}

type ScanGuard<'a> = (MutexGuard<'a, ()>, MutexGuard<'a, ()>);

pub struct Catalog {
    pub path: PathBuf,
    pub local: PathBuf,
    pub progress: Mutex<Progress>,
    pub cancel: AtomicBool,
    pub writer: Mutex<()>,
    scanner: Mutex<()>,
    creation: Mutex<()>,
    // Only the native picker can supply a locator. The webview gets a single-use ticket.
    pending_folder: Mutex<Option<PickedFolder>>,
    drive_login: network::cloud::Login,
    preview: Mutex<Option<subfolders::Preview>>,
}
impl Catalog {
    pub fn new(path: PathBuf) -> Self {
        Self {
            local: path
                .parent()
                .unwrap_or_else(|| std::path::Path::new("."))
                .to_path_buf(),
            path,
            progress: Mutex::default(),
            cancel: AtomicBool::new(false),
            writer: Mutex::default(),
            scanner: Mutex::default(),
            creation: Mutex::default(),
            pending_folder: Mutex::default(),
            drive_login: Default::default(),
            preview: Mutex::default(),
        }
    }
    // Maintenance and source removal must exclude both edits and active scans.
    pub fn exclusive(&self) -> Result<(MutexGuard<'_, ()>, ScanGuard<'_>)> {
        Ok((self.creation_guard()?, self.scan_guard()?))
    }
    fn creation_guard(&self) -> Result<MutexGuard<'_, ()>> {
        self.creation.try_lock().map_err(|_| Failure("busy"))
    }
    fn scan_guard(&self) -> Result<ScanGuard<'_>> {
        let scanner = self.scanner.try_lock().map_err(|_| Failure("busy"))?;
        let writer = self.writer.try_lock().map_err(|_| Failure("busy"))?;
        Ok((scanner, writer))
    }
    pub fn network_cache(&self) -> PathBuf {
        self.local.join("network-cache")
    }
    pub fn copies(&self) -> PathBuf {
        self.path.with_file_name("books")
    }
    pub fn downloads(&self, local: bool) -> PathBuf {
        if local {
            self.local.join("downloads")
        } else {
            self.path.with_file_name("downloads")
        }
    }
    pub fn downloaded(&self, uri: &str) -> Option<PathBuf> {
        let (prefix, digest) = uri.split_once(':')?;
        if !matches!(prefix, "download" | "local-download")
            || digest.len() != 64
            || !digest.bytes().all(|v| v.is_ascii_hexdigit())
        {
            return None;
        }
        Some(self.downloads(prefix == "local-download").join(digest))
    }
}

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase")]
pub enum Request {
    List,
    Home,
    Resume,
    ReadTarget {
        library: String,
        book: String,
    },
    Books {
        library: String,
    },
    Details {
        book: String,
    },
    OfflineState,
    NetworkKind,
    SaveOffline {
        policy: network::policy::Policy,
    },
    OfflinePin {
        source: String,
        folder: String,
        enabled: bool,
    },
    OfflinePlan,
    CleanOffline,
    CacheFiles {
        library: String,
        files: Vec<network::cache::offline::Selection>,
    },
    NetworkCover {
        book: String,
        file: String,
    },
    Image {
        id: String,
    },
    Create {
        name: String,
    },
    PickFolder,
    DiscardFolder {
        ticket: String,
    },
    PreviewLibraries {
        source: InitialSource,
    },
    DiscardPreview {
        ticket: String,
    },
    CreateLibraries {
        ticket: String,
        folders: Vec<String>,
        prefix: bool,
    },
    RefreshLibraries {
        libraries: Vec<String>,
        #[serde(default)]
        rescan: bool,
    },
    SetCatalogs {
        library: String,
        catalogs: Vec<String>,
    },
    CreateWithSource {
        name: String,
        source: InitialSource,
    },
    Remove {
        library: String,
    },
    Configure {
        library: String,
        name: String,
        recursive: bool,
        copy: bool,
        #[serde(rename = "evictFinished", default)]
        evict_finished: bool,
        #[serde(rename = "refreshOnStart")]
        refresh_on_start: bool,
        #[serde(rename = "folderView", default)]
        folder_view: bool,
        #[serde(rename = "rootPins", default)]
        root_pins: std::collections::BTreeMap<String, bool>,
    },
    Scan {
        library: String,
        mode: Mode,
    },
    Connections,
    SaveConnection {
        name: String,
        config: Box<network::Config>,
    },
    RenameConnection {
        id: String,
        name: String,
    },
    RemoveConnection {
        id: String,
    },
    BrowseNetwork {
        config: Box<connections::Input>,
    },
    ConnectNetwork {
        library: String,
        name: String,
        config: Box<connections::Input>,
    },
    DisconnectNetwork {
        library: String,
        source: String,
    },
    DrivePick {
        provider: network::Kind,
    },
    DriveLogin {
        provider: network::Kind,
        client: String,
        secret: String,
    },
    DriveFinish {
        ticket: String,
        code: String,
    },
    DriveCancel {
        ticket: String,
    },
    LocalAccess,
    Relink {
        file: String,
    },
    Status,
    Cancel,
    CancelStartup,
    Save {
        book: String,
        data: Box<Metadata>,
    },
    Reset {
        book: String,
    },
    Cover {
        book: String,
    },
    Prefer {
        book: String,
        file: String,
    },
    Favorite {
        books: Vec<String>,
        enabled: bool,
    },
    Collection {
        library: String,
        name: String,
    },
    CollectionBooks {
        library: String,
        id: String,
    },
    Candidates {
        id: String,
    },
    RenameCollection {
        id: String,
        name: String,
    },
    DeleteCollection {
        id: String,
    },
    Assign {
        books: Vec<String>,
        collection: String,
        enabled: bool,
    },
}
#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum InitialSource {
    Opds {
        catalogs: Vec<String>,
    },
    Folder {
        ticket: String,
    },
    Network {
        name: String,
        config: Box<connections::Input>,
    },
}
#[derive(Clone, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum Mode {
    Files,
    Folder,
    Refresh,
    Rescan,
    Startup,
    #[serde(skip)]
    Network(String),
}

pub type Result<T> = std::result::Result<T, Failure>;
#[derive(Debug)]
pub struct Failure(pub &'static str);
impl From<rusqlite::Error> for Failure {
    fn from(_: rusqlite::Error) -> Self {
        Self("database")
    }
}
impl From<std::io::Error> for Failure {
    fn from(e: std::io::Error) -> Self {
        Self(match e.kind() {
            std::io::ErrorKind::PermissionDenied => "permission",
            std::io::ErrorKind::NotFound => "missing",
            _ => "io",
        })
    }
}
pub fn id() -> String {
    uuid::Uuid::new_v4().to_string()
}

#[tauri::command]
pub async fn library(
    app: tauri::AppHandle,
    request: Request,
) -> std::result::Result<Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<Catalog>();
        let storage = app.state::<Native>();
        state.handle(&*storage, request).map_err(|Failure(code)| {
            log(
                "warn",
                match code {
                    "permission" => "permission.missing",
                    "database" => "database.failed",
                    _ => "library.operation_failed",
                },
            );
            code.to_owned()
        })
    })
    .await
    .map_err(|_| "io".to_owned())?
}

fn rows(db: &Connection, sql: &str, args: impl rusqlite::Params) -> Result<Value> {
    let mut stmt = db.prepare(sql)?;
    let list = stmt
        .query_map(args, |r| r.get::<_, String>(0))?
        .map(|s| serde_json::from_str(&s?).map_err(|_| Failure("database")))
        .collect::<Result<Vec<Value>>>()?;
    Ok(Value::Array(list))
}
fn books(db: &Connection, library: &str) -> Result<Value> {
    let items = rows(
        db,
        concat!(include_str!("books.sql"), " ORDER BY b.rowid DESC"),
        [library],
    )?;
    // Only opaque IDs, display labels and relative paths cross the webview boundary.
    let roots = rows(
        db,
        "SELECT json_object('id',s.id,'name',rtrim(s.label,'/'),'network',n.source IS NOT NULL,
            'paths',json((SELECT json_group_array(path) FROM library_folders WHERE source=s.id)))
         FROM sources s LEFT JOIN network_folders n ON n.source=s.id
         WHERE s.library=? AND s.directory=1 ORDER BY s.rowid",
        [library],
    )?;
    Ok(json!({"items":items,"roots":roots}))
}
// Never copy an endpoint or a sealed login into a library. A stale selection
// must roll back both the previous links and any new library in this transaction.
fn set_catalogs(tx: &rusqlite::Transaction<'_>, library: &str, catalogs: &[String]) -> Result<()> {
    if !tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM libraries WHERE id=?)",
        [library],
        |r| r.get::<_, bool>(0),
    )? {
        return Err(Failure("unavailable"));
    }
    tx.execute("DELETE FROM library_catalogs WHERE library=?", [library])?;
    let mut add = tx.prepare(
        "INSERT OR IGNORE INTO library_catalogs(library,feed) SELECT ?,id FROM feeds WHERE id=?",
    )?;
    for feed in catalogs {
        if add.execute(params![library, feed])? != 1 {
            return Err(Failure("catalogMissing"));
        }
    }
    Ok(())
}

fn valid_name(name: &str) -> Result<&str> {
    let name = name.trim();
    if name.is_empty() || name.len() > 512 {
        return Err(Failure("name"));
    }
    Ok(name)
}

fn insert_name(db: &Connection, library: Option<&str>, name: &str) -> Result<String> {
    let name = valid_name(name)?;
    let key = id();
    let inserted = if let Some(lib) = library {
        db.execute(
            "INSERT OR IGNORE INTO collections VALUES(?,?,?)",
            params![key, lib, name],
        )?
    } else {
        db.execute(
            "INSERT OR IGNORE INTO libraries(id,name) VALUES(?,?)",
            params![key, name],
        )?
    };
    if inserted == 0 {
        return Err(Failure("name"));
    }
    Ok(key)
}

pub fn index(db: &Connection, book: &str) -> Result<()> {
    let raw:String=db.query_row("SELECT COALESCE(m.overrides,f.metadata) FROM books b JOIN files f ON f.id=b.preferred LEFT JOIN metadata m ON m.book=b.id WHERE b.id=?",[book],|r|r.get(0))?;
    let meta: Metadata = serde_json::from_str(&raw).map_err(|_| Failure("database"))?;
    db.execute("DELETE FROM authors WHERE book=?", [book])?;
    db.execute("DELETE FROM tags WHERE book=?", [book])?;
    db.execute("DELETE FROM series WHERE book=?", [book])?;
    index_metadata(db, book, &meta)
}

// A newly inserted book already has decoded metadata and no stale index rows.
pub(crate) fn index_metadata(db: &Connection, book: &str, meta: &Metadata) -> Result<()> {
    for name in meta
        .author
        .split(';')
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        db.prepare_cached("INSERT OR IGNORE INTO authors VALUES(?,?)")?
            .execute([book, name])?;
    }
    for tag in [&meta.genres, &meta.tags]
        .iter()
        .flat_map(|s| s.split([',', ';']))
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        db.prepare_cached("INSERT OR IGNORE INTO tags VALUES(?,?)")?
            .execute([book, tag])?;
    }
    if !meta.series.is_empty() {
        db.prepare_cached("INSERT INTO series VALUES(?,?,?)")?
            .execute(params![book, meta.series, meta.number])?;
    }
    Ok(())
}

fn image_data(bytes: Option<Vec<u8>>) -> Value {
    json!(bytes.map(|b| format!("data:image/jpeg;base64,{}", BASE64_STANDARD.encode(b))))
}

pub fn artwork(db: &Connection, book: &str, bytes: &[u8], manual: bool) -> Result<()> {
    let jpeg = formats::thumbnail(bytes).ok_or(Failure("image"))?;
    store_artwork(db, book, &jpeg, manual)
}
pub(crate) fn store_artwork(db: &Connection, book: &str, jpeg: &[u8], manual: bool) -> Result<()> {
    db.execute(
        "DELETE FROM covers WHERE book=? AND manual=?",
        params![book, manual],
    )?;
    db.execute(
        "INSERT INTO covers(id,book,manual,jpeg) VALUES(?,?,?,?)",
        params![id(), book, manual, jpeg],
    )?;
    if !manual {
        crate::maintenance::trim_covers(db)?;
    }
    log("info", "cover.generated");
    Ok(())
}

impl Catalog {
    pub fn handle(&self, storage: &dyn Storage, req: Request) -> Result<Value> {
        use Request::*;
        match req {
            DrivePick { provider } => {
                let _guard = self.creation_guard()?;
                return network::cloud::pick(storage, provider);
            }
            DriveLogin {
                provider,
                client,
                secret,
            } => return self.drive_login.start(storage, provider, client, secret),
            DriveFinish { ticket, code } => {
                return self.drive_login.finish(storage, &ticket, &code);
            }
            DriveCancel { ticket } => return self.drive_login.cancel(&ticket),
            PickFolder => {
                let _guard = self.creation_guard()?;
                let Some(uri) = storage.pick("folder")?.into_iter().next() else {
                    return Ok(Value::Null);
                };
                let ticket = id();
                let label = storage.label(&uri);
                let result = json!({"ticket":ticket,"label":label.trim_end_matches('/')});
                *self.pending_folder.lock().unwrap() = Some(PickedFolder { ticket, uri, label });
                return Ok(result);
            }
            DiscardFolder { ticket } => {
                self.pending_folder
                    .lock()
                    .unwrap()
                    .take_if(|folder| folder.ticket == ticket);
                return Ok(Value::Null);
            }
            DiscardPreview { ticket } => {
                self.preview.lock().unwrap().take_if(|p| p.ticket == ticket);
                return Ok(Value::Null);
            }
            Status => return Ok(json!(*self.progress.lock().unwrap())),
            CancelStartup => {
                let progress = self.progress.lock().unwrap();
                if progress.startup && progress.busy {
                    self.cancel.store(true, Ordering::Relaxed);
                }
                return Ok(Value::Null);
            }
            Cancel => {
                self.cancel.store(true, Ordering::Relaxed);
                return Ok(Value::Null);
            }
            _ => {}
        }
        let mut db = database::open(&self.path)?;

        match &req {
            NetworkKind => return Ok(json!(storage.network())),
            OfflineState => return network::policy::state(&db, storage),
            OfflinePlan => return network::policy::pinned_files(&db),
            SaveOffline { policy } => {
                policy.save(&db)?;
                return network::policy::state(&db, storage);
            }
            OfflinePin {
                source,
                folder,
                enabled,
            } => {
                network::policy::pin(&db, source, folder, *enabled)?;
                return network::policy::state(&db, storage);
            }
            CleanOffline => {
                let _scan = self.scan_guard()?;
                network::cache::cleanup(self, &mut db)?;
                return network::policy::state(&db, storage);
            }
            CacheFiles { library, files } => {
                let _scan = self.scanner.try_lock().map_err(|_| Failure("busy"))?;
                return scan::cache_files(self, &db, storage, library, files);
            }
            Scan {
                library,
                mode: Mode::Startup,
            } => {
                let _scan = self.scanner.try_lock().map_err(|_| Failure("busy"))?;
                let enabled: bool = db.query_row(
                    "SELECT refresh_on_start FROM libraries WHERE id=?",
                    [library],
                    |row| row.get(0),
                )?;
                if !enabled {
                    return Ok(json!(Progress::default()));
                }
                return scan::start(self, &mut db, storage, library, Mode::Startup, None);
            }
            Connections => {
                return rows(
                    &db,
                    "SELECT json_object('id',id,'name',name,'provider',provider,'canSync',can_sync,
                    'uses',(SELECT count(*) FROM network_links WHERE connection=c.id))
                     FROM network_connections c ORDER BY name COLLATE NOCASE",
                    [],
                );
            }
            List => {
                return rows(
                    &db,
                    "SELECT json_object('id',id,'name',name,'recursive',recursive,'copy',copy,'evictFinished',evict_finished,
                    'refreshOnStart',refresh_on_start,'folderView',folder_view,
                    'hasSources',EXISTS(SELECT 1 FROM sources s WHERE s.library=l.id
                      AND s.locator NOT LIKE 'archive:%' AND s.locator NOT LIKE 'download:%' AND s.locator NOT LIKE 'local-download:%'),
                    'bookCount',(SELECT count(*) FROM books b WHERE b.library=l.id),
                    'collections',json((SELECT json_group_array(json_object(
                     'id',c.id,'name',c.name,'bookCount',(SELECT count(*) FROM members WHERE collection=c.id))
                     ORDER BY c.name COLLATE NOCASE) FROM collections c WHERE c.library=l.id)),
                    'catalogs',json((SELECT json_group_array(json_object(
                     'id',f.id,'name',f.label) ORDER BY f.label COLLATE NOCASE,f.id)
                     FROM library_catalogs lc JOIN feeds f ON f.id=lc.feed WHERE lc.library=l.id)),
                    'network',json((SELECT json_group_array(json_object(
                     'id',s.id,'name',rtrim(s.label,'/'),'provider',n.provider))
                     FROM sources s JOIN network_folders n ON n.source=s.id WHERE s.library=l.id)),
                    'systemSmb',json(?)) FROM libraries l ORDER BY name",
                    [if cfg!(target_os = "android") {
                        "true"
                    } else {
                        "false"
                    }],
                );
            }
            Resume => {
                // The saved anchor belongs to the exact file, even after changing formats.
                let recent = rows(
                    &db,
                    "SELECT json_object('id',b.id,'library',b.library,'file',f.id,
                         'progress',p.fraction,'title',json_extract(coalesce(m.overrides,f.metadata),'$.title'))
                     FROM reading_progress p JOIN books b ON p.book=b.id
                     JOIN files f ON f.id=p.file JOIN editions e ON e.id=f.edition AND e.book=b.id
                     LEFT JOIN metadata m ON m.book=b.id
                     WHERE p.status IN ('reading','rereading') AND p.last_read IS NOT NULL
                       AND EXISTS (SELECT 1 FROM file_references r
                         WHERE r.file=f.id AND r.missing=0 AND r.locator NOT LIKE 'network:%')
                     ORDER BY p.last_read DESC,p.rowid DESC LIMIT 1",
                    [],
                )?;
                return Ok(recent[0].clone());
            }
            Home => {
                // Return only opaque preview IDs. Never read book files or image bytes here.
                const PREVIEW: &str = "'cover',(SELECT id FROM covers WHERE book=b.id ORDER BY manual DESC LIMIT 1),
                     'remoteFile',CASE WHEN EXISTS (SELECT 1 FROM file_references r
                         WHERE r.file=f.id AND r.missing=0 AND r.locator LIKE 'remote:%')
                       AND NOT EXISTS (SELECT 1 FROM file_references r WHERE r.file=f.id AND r.missing=0
                         AND r.locator NOT LIKE 'remote:%' AND r.locator NOT LIKE 'network:%')
                       THEN f.id END";
                let shelf = |favorites: bool| {
                    rows(
                        &db,
                        &format!(
                            "SELECT json_object('id',b.id,'library',b.library,{PREVIEW},
                            'title',json_extract(coalesce(m.overrides,f.metadata),'$.title'))
                     FROM books b JOIN files f ON f.id=b.preferred
                     LEFT JOIN metadata m ON m.book=b.id
                     WHERE NOT ? OR EXISTS(SELECT 1 FROM favorites WHERE book=b.id)
                     ORDER BY b.rowid DESC LIMIT 4"
                        ),
                        [favorites],
                    )
                };
                let opened = rows(
                    &db,
                    &format!("SELECT json_object('id',b.id,'library',b.library,{PREVIEW},'progress',p.fraction,'status',p.status,
                         'title',json_extract(coalesce(m.overrides,f.metadata),'$.title'))
                     FROM reading_progress p JOIN books b ON p.book=b.id JOIN files f ON f.id=p.file
                     LEFT JOIN metadata m ON m.book=b.id
                     WHERE b.preferred=p.file AND p.last_read IS NOT NULL ORDER BY p.last_read DESC,p.rowid DESC LIMIT 4"),
                    [],
                )?;
                let sessions: i64 =
                    db.query_row("SELECT count(*) FROM reading_sessions", [], |row| {
                        row.get(0)
                    })?;
                return Ok(
                    json!({"favorites":shelf(true)?,"added":shelf(false)?,"opened":opened,"sessions":sessions}),
                );
            }
            ReadTarget { library, book } => {
                // Both predicates are required. A deep link must never escape its library.
                let result = rows(
                    &db,
                    concat!(include_str!("books.sql"), " AND b.id=?2"),
                    params![library, book],
                )?;
                return Ok(result[0].clone());
            }
            Books { library } => return books(&db, library),
            CollectionBooks { library, id } => {
                return rows(
                    &db,
                    concat!(
                        include_str!("books.sql"),
                        " AND b.id IN (SELECT book FROM members WHERE collection=?2) ORDER BY b.rowid DESC"
                    ),
                    params![library, id],
                );
            }
            Candidates { id } => {
                return rows(&db,
                    "SELECT json_object('id',b.id,
                        'title',json_extract(coalesce(m.overrides,f.metadata),'$.title'),
                        'author',json_extract(coalesce(m.overrides,f.metadata),'$.author'))
                     FROM collections c JOIN books b ON b.library=c.library
                     JOIN files f ON f.id=b.preferred LEFT JOIN metadata m ON m.book=b.id
                     WHERE c.id=? AND NOT EXISTS (
                         SELECT 1 FROM members WHERE collection=c.id AND book=b.id)
                     ORDER BY json_extract(coalesce(m.overrides,f.metadata),'$.title') COLLATE NOCASE, b.id",
                    [id]);
            }
            Details { book } => {
                let data:String=db.query_row(
                    "SELECT coalesce(m.overrides,f.metadata) FROM books b JOIN files f ON f.id=b.preferred
                     LEFT JOIN metadata m ON m.book=b.id WHERE b.id=?",[book],|r|r.get(0))?;
                return serde_json::from_str(&data).map_err(|_| Failure("database"));
            }
            NetworkCover { book, file } => {
                let image = network::cache::preview(&mut db, storage, book, file)?;
                return Ok(image_data(image));
            }
            Image { id } => {
                let v: Option<Vec<u8>> = db
                    .query_row("SELECT jpeg FROM covers WHERE id=?", [id], |r| r.get(0))
                    .optional()?;
                return Ok(image_data(v));
            }
            _ => {}
        }
        let _guards = match &req {
            // These edits leave scan targets intact. SQLite serializes the short
            // writes with index batches. A running scan keeps its source options.
            Configure { .. }
            | Collection { .. }
            | RenameCollection { .. }
            | DeleteCollection { .. }
            | Assign { .. }
            | Favorite { .. }
            | Save { .. }
            | Reset { .. }
            | Prefer { .. }
            | Cover { .. }
            | Create { .. }
            | PreviewLibraries { .. }
            | CreateLibraries { .. }
            | SetCatalogs { .. }
            | CreateWithSource { .. }
            | LocalAccess
            | BrowseNetwork { .. } => (Some(self.creation_guard()?), None),
            Scan { .. } | RefreshLibraries { .. } | ConnectNetwork { .. } | Relink { .. } => {
                (None, Some(self.scan_guard()?))
            }
            _ => (Some(self.creation_guard()?), Some(self.scan_guard()?)),
        };
        match req {
            Create { name } => return insert_name(&db, None, &name).map(Value::String),
            Collection { library, name } => {
                return insert_name(&db, Some(&library), &name).map(Value::String);
            }
            PreviewLibraries { source } => return self.preview_libraries(&db, storage, source),
            CreateLibraries {
                ticket,
                folders,
                prefix,
            } => return self.create_libraries(&mut db, storage, &ticket, folders, prefix),
            RefreshLibraries { libraries, rescan } => {
                return scan::refresh_libraries(self, &mut db, storage, &libraries, rescan);
            }
            SetCatalogs { library, catalogs } => {
                let tx = db.transaction()?;
                set_catalogs(&tx, &library, &catalogs)?;
                tx.commit()?;
            }
            CreateWithSource { name, source } => {
                let name = valid_name(&name)?;
                let library = match source {
                    InitialSource::Opds { catalogs } => {
                        if catalogs.is_empty() {
                            return Err(Failure("catalogMissing"));
                        }
                        let tx = db.transaction()?;
                        let library = insert_name(&tx, None, name)?;
                        set_catalogs(&tx, &library, &catalogs)?;
                        tx.commit()?;
                        library
                    }
                    InitialSource::Folder { ticket } => {
                        let mut pending = self.pending_folder.lock().unwrap();
                        let folder = pending
                            .as_ref()
                            .filter(|folder| folder.ticket == ticket)
                            .ok_or(Failure("cancelled"))?;
                        let tx = db.transaction()?;
                        let library = insert_name(&tx, None, name)?;
                        tx.execute(
                            "INSERT INTO sources VALUES(?,?,?,?,1,0)",
                            params![id(), library, folder.uri, folder.label],
                        )?;
                        tx.commit()?;
                        *pending = None;
                        library
                    }
                    InitialSource::Network {
                        name: label,
                        config,
                    } => {
                        let draft = network::prepare(&db, storage, &label, *config)?;
                        let tx = db.transaction()?;
                        let library = insert_name(&tx, None, name)?;
                        network::connect(&tx, storage, &library, draft)?;
                        tx.commit()?;
                        library
                    }
                };
                return Ok(Value::String(library));
            }
            Remove { library } => {
                db.execute("DELETE FROM libraries WHERE id=?", [library])?;
            }
            RenameCollection { id, name } => {
                if db.execute(
                    "UPDATE OR IGNORE collections SET name=? WHERE id=?",
                    params![valid_name(&name)?, id],
                )? == 0
                {
                    return Err(Failure("name"));
                }
            }
            DeleteCollection { id } => {
                db.execute("DELETE FROM collections WHERE id=?", [id])?;
            }
            Configure {
                library,
                name,
                recursive,
                copy,
                evict_finished,
                refresh_on_start,
                folder_view,
                root_pins,
            } => {
                let tx = db.transaction()?;
                if tx.execute(
                    "UPDATE OR IGNORE libraries SET name=?,recursive=?,copy=?,evict_finished=?,refresh_on_start=?,folder_view=? WHERE id=?",
                    params![valid_name(&name)?, recursive, copy, evict_finished, refresh_on_start, folder_view, library],
                )? == 0 {
                    return Err(Failure("name"));
                }
                for (source, enabled) in &root_pins {
                    let belongs: bool = tx.query_row(
                        "SELECT EXISTS(SELECT 1 FROM sources s JOIN network_folders n ON n.source=s.id
                         WHERE s.id=? AND s.library=?)",
                        params![source, library],
                        |row| row.get(0),
                    )?;
                    if !belongs {
                        return Err(Failure("networkFolder"));
                    }
                    network::policy::pin(&tx, source, "", *enabled)?;
                }
                let state = if root_pins.is_empty() {
                    Value::Null
                } else {
                    network::policy::state(&tx, storage)?
                };
                tx.commit()?;
                return Ok(state);
            }
            Scan { library, mode } => {
                return scan::start(self, &mut db, storage, &library, mode, None);
            }
            LocalAccess => return Ok(json!(storage.local_access())),
            SaveConnection { name, config } => {
                return connections::save(&db, storage, &name, *config);
            }
            RenameConnection { id, name } => connections::rename(&db, &id, &name)?,
            RemoveConnection { id } => connections::remove(&db, &id)?,
            BrowseNetwork { config } => return network::browse_input(&db, storage, &config),
            ConnectNetwork {
                library,
                name,
                config,
            } => {
                let draft = network::prepare(&db, storage, &name, *config)?;
                let tx = db.transaction()?;
                let source = network::connect(&tx, storage, &library, draft)?;
                tx.commit()?;
                return scan::start(
                    self,
                    &mut db,
                    storage,
                    &library,
                    Mode::Network(source),
                    None,
                );
            }
            DisconnectNetwork { library, source } => {
                network::disconnect(&mut db, &library, &source)?
            }
            Relink { file } => {
                let (lib, digest): (String, String) = db.query_row(
                    "SELECT library,fingerprint FROM files WHERE id=?",
                    [file],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )?;
                return scan::start(self, &mut db, storage, &lib, Mode::Files, Some(digest));
            }
            Save { book, data } => {
                if !data.valid() {
                    return Err(Failure("metadata"));
                }
                let tx = db.transaction()?;
                tx.execute(
                    "INSERT OR REPLACE INTO metadata VALUES(?,?)",
                    params![book, json!(data).to_string()],
                )?;
                index(&tx, &book)?;
                tx.commit()?;
            }
            Reset { book } => {
                let tx = db.transaction()?;
                tx.execute("DELETE FROM metadata WHERE book=?", [&book])?;
                tx.execute("DELETE FROM covers WHERE book=? AND manual=1", [&book])?;
                index(&tx, &book)?;
                tx.commit()?;
            }
            Prefer { book, file } => {
                let tx = db.transaction()?;
                if tx.execute("UPDATE books SET preferred=?1 WHERE id=?2 AND EXISTS(SELECT 1 FROM files f JOIN editions e ON e.id=f.edition WHERE f.id=?1 AND e.book=?2)",params![file,book])?!=1{return Err(Failure("invalid"))}
                index(&tx, &book)?;
                tx.commit()?;
            }
            Cover { book } => {
                if let Some(uri) = storage.pick("cover")?.first() {
                    let mut buf = Vec::new();
                    storage
                        .open(uri)?
                        .take(formats::IMAGE_LIMIT + 1)
                        .read_to_end(&mut buf)?;
                    let tx = db.transaction()?;
                    artwork(&tx, &book, &buf, true).inspect_err(|_| log("warn", "cover.failed"))?;
                    tx.commit()?;
                }
            }
            Favorite { books, enabled } => {
                let tx = db.transaction()?;
                for book in books {
                    tx.execute(
                        if enabled {
                            "INSERT OR IGNORE INTO favorites VALUES(?)"
                        } else {
                            "DELETE FROM favorites WHERE book=?"
                        },
                        [book],
                    )?;
                }
                tx.commit()?;
            }
            Assign {
                books,
                collection,
                enabled,
            } => {
                let tx = db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
                let mut valid = tx.prepare(
                    "SELECT EXISTS(SELECT 1 FROM collections c JOIN books b ON b.library=c.library
                     WHERE c.id=? AND b.id=?)",
                )?;
                for book in books {
                    if !valid.query_row([&collection, &book], |row| row.get::<_, bool>(0))? {
                        return Err(Failure("membership"));
                    }
                    let sql = if enabled {
                        "INSERT OR IGNORE INTO members VALUES(?,?)"
                    } else {
                        "DELETE FROM members WHERE collection=? AND book=?"
                    };
                    tx.execute(sql, [&collection, &book])?;
                }
                drop(valid);
                tx.commit()?;
            }
            _ => unreachable!(),
        }
        Ok(Value::Null)
    }
}
