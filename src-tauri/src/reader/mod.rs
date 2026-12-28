mod archive;
#[cfg(test)]
mod profile;

use crate::activity::Checkpoint;
use crate::{
    catalog::{Catalog, id},
    database,
    storage::{Native, Storage},
};
use archive::Archive;
pub(crate) use archive::resolve as archive_path;
use rusqlite::OptionalExtension;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    fs::File,
    io::{Read, Seek, SeekFrom, Write},
    sync::{
        Mutex,
        atomic::{AtomicU64, Ordering},
    },
};
use tauri::Manager;

type Result<T> = std::result::Result<T, &'static str>;
const MIB: u64 = 1024 * 1024;
#[derive(Default)]
pub struct Reader {
    generation: AtomicU64,
    session: Mutex<Option<Session>>,
    #[cfg(windows)]
    closing: std::sync::atomic::AtomicBool,
    #[cfg(windows)]
    ready: std::sync::atomic::AtomicBool,
}

#[tauri::command]
pub fn shutdown_complete(reader: tauri::State<'_, Reader>) {
    #[cfg(windows)]
    if reader.closing.load(Ordering::Acquire) {
        reader.ready.store(true, Ordering::Release);
    }
    #[cfg(not(windows))]
    let _ = reader;
}

// Give the WebView time to drain reader saves and run app-wide sync on normal close.
// Never block the UI thread, including when a native read holds the session lock.
#[cfg(windows)]
pub fn finish_before_close(window: &tauri::Window, event: &tauri::WindowEvent) {
    let tauri::WindowEvent::CloseRequested { api, .. } = event else {
        return;
    };
    let reader = window.state::<Reader>();
    let Some(webview) = window.get_webview_window(window.label()) else {
        return;
    };
    api.prevent_close();
    if reader.closing.swap(true, Ordering::AcqRel) {
        return;
    }
    if webview
        .eval("window.dispatchEvent(new Event('strigis-close'))")
        .is_err()
    {
        crate::log("warn", "session.shutdown_failed");
    }
    tauri::async_runtime::spawn_blocking(move || {
        for _ in 0..120 {
            std::thread::sleep(std::time::Duration::from_millis(50));
            if webview.state::<Reader>().ready.load(Ordering::Acquire) {
                let _ = webview.destroy();
                return;
            }
        }
        crate::log("warn", "session.shutdown_timeout");
        let _ = webview.destroy();
    });
}
struct Session {
    token: String,
    book: String,
    file: String,
    source: Source,
    sections: Vec<Section>,
}
enum Source {
    Archive(Archive),
    Raw(File),
    Text,
}
enum Part {
    Entry,
    Text(String),
    Range(u64, u64),
}
#[derive(Serialize)]
struct Section {
    key: String,
    title: String,
    #[serde(skip)]
    part: Part,
}
#[derive(Serialize, Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Anchor {
    pub key: String,
    pub offset: u32,
    pub ratio: f64,
}

fn xml(bytes: &[u8]) -> Result<roxmltree::Document<'_>> {
    let text = std::str::from_utf8(bytes).map_err(|_| "invalid")?;
    // Strip a simple external DOCTYPE declaration. Never resolve DTDs or entities.
    let cleaned = if let Some((_, tail)) = text.split_once("<!DOCTYPE") {
        let (declaration, body) = tail.split_once('>').ok_or("invalid")?;
        if declaration.contains('[') {
            return Err("invalid");
        }
        body
    } else {
        text
    };
    roxmltree::Document::parse_with_options(
        cleaned,
        roxmltree::ParsingOptions {
            nodes_limit: 120000,
            ..Default::default()
        },
    )
    .map_err(|_| "invalid")
}

fn split_text(text: &str, title: &str, out: &mut Vec<Section>) {
    let mut remaining = text.trim();
    while !remaining.is_empty() {
        let mut end = remaining.len().min(48000);
        if end < remaining.len() {
            end = remaining.floor_char_boundary(end);
            if let Some(i) = remaining[..end].rfind(['\n', ' ']).filter(|i| *i > 24000) {
                end = i
            }
        }
        out.push(Section {
            key: out.len().to_string(),
            title: title.chars().take(180).collect(),
            part: Part::Text(remaining[..end].to_owned()),
        });
        remaining = remaining[end..].trim_start();
    }
}
fn fiction(bytes: &[u8]) -> Result<Vec<Section>> {
    let doc = xml(bytes)?;
    if !doc.root_element().has_tag_name("FictionBook") {
        return Err("invalid");
    }
    let mut sections = Vec::new();
    for body in doc
        .root_element()
        .children()
        .filter(|n| n.has_tag_name("body"))
    {
        let mut text = String::new();
        let mut title = String::new();
        for p in body
            .descendants()
            .filter(|n| n.has_tag_name("p") || n.has_tag_name("v") || n.has_tag_name("subtitle"))
        {
            if p.ancestors().skip(1).any(|n| n.has_tag_name("p")) {
                continue;
            }
            let value = p
                .descendants()
                .filter(|n| n.is_text())
                .filter_map(|n| n.text())
                .collect::<String>();
            if p.parent().is_some_and(|n| n.has_tag_name("title")) {
                split_text(&text, &title, &mut sections);
                text.clear();
                title = value.clone();
            }
            text.push_str(&value);
            text.push_str("\n\n");
            if sections.len() > 3000 || text.len() > 16 * 1024 * 1024 {
                return Err("limit");
            }
        }
        split_text(&text, &title, &mut sections);
    }
    Ok(sections)
}

// A bounded private snapshot works for non-seekable SAF streams and prevents a
// changed source being read under another book's saved anchor.
pub(crate) fn snapshot(
    catalog: &Catalog,
    storage: &dyn Storage,
    db: &rusqlite::Connection,
    file: &str,
    fp: &str,
    size: u64,
    cancel: &impl Fn() -> bool,
) -> Result<File> {
    if fp.len() != 64 || !fp.bytes().all(|c| c.is_ascii_hexdigit()) || size == 0 {
        return Err("invalid");
    }
    let mut stmt=db.prepare("SELECT locator FROM file_references WHERE file=? AND missing=0 AND locator NOT LIKE 'network:%' AND locator NOT LIKE 'remote:%' ORDER BY locator LIKE 'managed:%' DESC").map_err(|_|"database")?;
    let refs = stmt
        .query_map([file], |r| r.get::<_, String>(0))
        .map_err(|_| "database")?;
    let mut error = "access";
    for item in refs {
        let locator = item.map_err(|_| "database")?;
        let cached = locator == format!("cache:{fp}:{file}");
        let input = if let Some(path) = catalog.downloaded(&locator) {
            File::open(path)
        } else if cached {
            File::open(catalog.network_cache().join(fp))
        } else if locator == format!("managed:{fp}") {
            File::open(catalog.copies().join(fp))
        } else {
            storage.open(&locator)
        };
        let Ok(mut input) = input else { continue };
        // The network cache is app-private and only replaced atomically.
        // Reuse its verified file handle without writing another full copy.
        let mut temp = if cached {
            None
        } else {
            Some(
                tempfile::tempfile_in(catalog.path.parent().ok_or("access")?)
                    .map_err(|_| "access")?,
            )
        };
        let mut buf = vec![0; 128 * 1024];
        let mut total = 0;
        let mut hash = Sha256::new();
        loop {
            if cancel() {
                return Err("cancelled");
            }
            let n = input.read(&mut buf).map_err(|_| "access")?;
            if n == 0 {
                break;
            }
            total += n as u64;
            if total > size {
                break;
            }
            hash.update(&buf[..n]);
            if let Some(temp) = &mut temp {
                temp.write_all(&buf[..n]).map_err(|_| "access")?;
            }
        }
        if total == size && crate::scan::fingerprint(hash) == fp {
            let mut verified = temp.unwrap_or(input);
            verified.rewind().map_err(|_| "access")?;
            return Ok(verified);
        }
        error = "changed";
    }
    Err(error)
}

fn palm(file: &mut File, size: u64) -> Result<()> {
    let mut head = [0; 82];
    file.read_exact(&mut head).map_err(|_| "invalid")?;
    let offset = u32::from_be_bytes(head[78..82].try_into().unwrap()) as u64;
    file.seek(SeekFrom::Start(offset)).map_err(|_| "invalid")?;
    let mut record = [0; 40];
    file.read_exact(&mut record).map_err(|_| "invalid")?;
    if &head[60..68] != b"BOOKMOBI" || &record[16..20] != b"MOBI" {
        return Err("invalid");
    }
    if record[12..14] != [0, 0] {
        return Err("protected");
    }
    if !matches!(record[0..2], [0, 1 | 2]) {
        return Err("unsupported");
    }
    let length = u32::from_be_bytes(record[4..8].try_into().unwrap());
    if u64::from(length) > 16 * MIB || size > 24 * MIB {
        return Err("limit");
    }
    Ok(())
}

pub(crate) fn file_limit(format: &str) -> u64 {
    let mib = match format {
        "PDF" => 64,
        "TXT" | "FB2" => 16,
        "MOBI" | "AZW3" => 24,
        _ => 512,
    };
    mib * MIB
}

pub fn validate_download(f: File, format: &str, size: u64) -> Result<()> {
    prepare(f, format, size).map(|_| ())
}
fn prepare(mut f: File, format: &str, size: u64) -> Result<(Source, Vec<Section>)> {
    let mut parts = Vec::new();
    let source = match format {
        "EPUB" | "CBZ" => {
            let mut archive = Archive::open(f)?;
            if format == "EPUB" {
                parts = archive.epub()?
            } else {
                for key in &archive.images {
                    parts.push(Section {
                        key: key.clone(),
                        title: String::new(),
                        part: Part::Entry,
                    })
                }
            }
            Source::Archive(archive)
        }
        "TXT" | "FB2" => {
            let mut bytes = Vec::new();
            f.read_to_end(&mut bytes).map_err(|_| "access")?;
            if format == "FB2" {
                parts = fiction(&bytes)?
            } else {
                let text = std::str::from_utf8(&bytes).map_err(|_| "invalid")?;
                if text.contains('\0') {
                    return Err("invalid");
                }
                split_text(text, "", &mut parts)
            }
            Source::Text
        }
        "PDF" | "MOBI" | "AZW3" => {
            if format != "PDF" {
                palm(&mut f, size)?
            }
            for i in 0..size.div_ceil(MIB) {
                parts.push(Section {
                    key: i.to_string(),
                    title: String::new(),
                    part: Part::Range(i * MIB, (size - i * MIB).min(MIB)),
                })
            }
            Source::Raw(f)
        }
        _ => return Err("unsupported"),
    };
    if parts.is_empty() {
        return Err("invalid");
    }
    Ok((source, parts))
}
fn image(bytes: &[u8]) -> Result<Vec<u8>> {
    let mut decoder = image::ImageReader::new(std::io::Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|_| "invalid")?;
    let mut limits = image::Limits::default();
    limits.max_alloc = Some(80 * MIB);
    limits.max_image_width = Some(8192);
    limits.max_image_height = Some(8192);
    decoder.limits(limits);
    let pixels = decoder.decode().map_err(|_| "invalid")?;
    let rgb = if pixels.width() > 2400 || pixels.height() > 3200 {
        pixels.thumbnail(2400, 3200).into_rgb8()
    } else {
        pixels.into_rgb8()
    };
    let mut out = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 91)
        .encode_image(&rgb)
        .map_err(|_| "invalid")?;
    Ok(out)
}

impl Session {
    fn part(&mut self, index: usize, asset: bool) -> Result<Vec<u8>> {
        if asset && let Source::Archive(ref mut archive) = self.source {
            let name = archive.images.get(index).ok_or("invalid")?.clone();
            return image(&archive.read(&name, true)?);
        }
        let section = self.sections.get(index).ok_or("invalid")?;
        match (&mut self.source, &section.part) {
            (Source::Text, Part::Text(text)) => Ok(text.as_bytes().to_vec()),
            (Source::Raw(f), Part::Range(start, len)) => {
                f.seek(SeekFrom::Start(*start)).map_err(|_| "access")?;
                let mut data = vec![0; *len as usize];
                f.read_exact(&mut data).map_err(|_| "access")?;
                Ok(data)
            }
            (Source::Archive(archive), Part::Entry) => archive.read(&section.key, false),
            _ => Err("invalid"),
        }
    }
}

impl Reader {
    pub fn owns(&self, token: &str) -> bool {
        self.session
            .lock()
            .is_ok_and(|s| s.as_ref().is_some_and(|s| s.token == token))
    }

    pub(crate) fn open(
        &self,
        catalog: &Catalog,
        storage: &dyn Storage,
        book: String,
        file: String,
        ticket: u64,
    ) -> Result<Value> {
        let mut db = database::open(&catalog.path).map_err(|_| "database")?;
        let (format,fp,size):(String,String,i64)=db.query_row("SELECT f.format,f.fingerprint,f.size FROM files f JOIN editions e ON f.edition=e.id WHERE f.id=? AND e.book=?",[&file,&book],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?))).map_err(|_|"access")?;
        let limit = file_limit(&format);
        if size == 0 || size > limit as i64 {
            return Err("limit");
        }
        let cancelled = || self.generation.load(Ordering::Acquire) != ticket;
        let mut active = self.session.lock().map_err(|_| "cancelled")?;
        if cancelled() {
            return Err("cancelled");
        }
        *active = None;
        let digest = fp.split(':').next().ok_or("invalid")?;
        let local = if fp.starts_with("pending:") {
            Err("access")
        } else if size > 0 {
            snapshot(
                catalog,
                storage,
                &db,
                &file,
                digest,
                size as u64,
                &cancelled,
            )
        } else {
            return Err("invalid");
        };
        let (snapshot, size) = match local {
            Ok(data) => (data, size as u64),
            Err(error @ ("access" | "changed")) => {
                let remote:bool = db.query_row("SELECT EXISTS(SELECT 1 FROM file_references WHERE file=? AND missing=0 AND locator LIKE 'remote:%')",
                    [&file],|r| r.get(0)).map_err(|_| "database")?;
                if !remote {
                    return Err(error);
                }
                crate::network::cache::fetch(catalog, storage, &mut db, &book, &file, &cancelled)
                    .map_err(|e| e.0)?
            }
            Err(error) => return Err(error),
        };
        db.execute(
            "UPDATE cache_usage SET accessed=unixepoch() WHERE file=?",
            [&file],
        )
        .map_err(|_| "database")?;
        let parsing = crate::diagnostics::performance::time("parse");
        let (mut source, sections) = prepare(snapshot, &format, size)?;
        let styles = match &mut source {
            Source::Archive(a) if format == "EPUB" => a.styles(),
            _ => Vec::new(),
        };
        drop(parsing);
        if cancelled() {
            return Err("cancelled");
        }
        let saved: Option<String> = db
            .query_row(
                "SELECT locator FROM reading_progress WHERE book=? AND file=?",
                [&book, &file],
                |r| r.get(0),
            )
            .optional()
            .map_err(|_| "database")?;
        let anchor = saved.and_then(|s| serde_json::from_str::<Anchor>(&s).ok());
        let token = id();
        let images = match &source {
            Source::Archive(a) => a.images.as_slice(),
            _ => &[],
        };
        let cache: u32 = db
            .query_row("SELECT sections FROM storage_policy", [], |r| r.get(0))
            .map_err(|_| "database")?;
        let info = json!({"token":token,"format":format,"sections":sections,"images":images,"styles":styles,"anchor":anchor,"size":size,"cacheSections":cache});
        *active = Some(Session {
            token,
            book,
            file,
            source,
            sections,
        });
        Ok(info)
    }
    fn save(
        &self,
        catalog: &Catalog,
        token: &str,
        anchor: Anchor,
        fraction: f64,
        checkpoint: Checkpoint,
    ) -> Result<()> {
        if anchor.key.len() > 2048
            || !(0.0..=1.0).contains(&anchor.ratio)
            || !(0.0..=1.0).contains(&fraction)
        {
            return Err("invalid");
        }
        let active = self.session.lock().map_err(|_| "cancelled")?;
        let session = active
            .as_ref()
            .filter(|s| s.token == token)
            .ok_or("cancelled")?;
        let mut db = database::open(&catalog.path).map_err(|_| "database")?;
        checkpoint
            .persist(&mut db, &session.book, &session.file, &anchor, fraction)
            .map_err(|_| {
                crate::log("warn", "progress.save_failed");
                "database"
            })
    }
}
#[tauri::command]
pub async fn open_reader(app: tauri::AppHandle, book: String, file: String) -> Result<Value> {
    let ticket = app
        .state::<Reader>()
        .generation
        .fetch_add(1, Ordering::AcqRel)
        + 1;
    tauri::async_runtime::spawn_blocking(move || {
        let result = app.state::<Reader>().open(
            &app.state::<Catalog>(),
            &*app.state::<Native>(),
            book,
            file,
            ticket,
        );
        crate::log(
            if result.is_ok() { "info" } else { "warn" },
            if result.is_ok() {
                "reader.opened"
            } else {
                "reader.failed"
            },
        );
        result
    })
    .await
    .map_err(|_| "invalid")?
}
#[tauri::command]
pub async fn reader_image_sizes(
    app: tauri::AppHandle,
    token: String,
    indices: Vec<usize>,
) -> Result<Vec<Option<(u32, u32)>>> {
    if indices.len() > 24 {
        return Err("limit");
    }
    tauri::async_runtime::spawn_blocking(move || {
        let reader = app.state::<Reader>();
        let mut active = reader.session.lock().map_err(|_| "cancelled")?;
        let session = active
            .as_mut()
            .filter(|s| s.token == token)
            .ok_or("cancelled")?;
        let Source::Archive(archive) = &mut session.source else {
            return Err("invalid");
        };
        Ok(indices.into_iter().map(|i| archive.image_size(i)).collect())
    })
    .await
    .map_err(|_| "invalid")?
}
#[tauri::command]
pub async fn reader_part(
    app: tauri::AppHandle,
    token: String,
    index: usize,
    asset: bool,
) -> Result<tauri::ipc::Response> {
    tauri::async_runtime::spawn_blocking(move || {
        let reader = app.state::<Reader>();
        let mut active = reader.session.lock().map_err(|_| "cancelled")?;
        let session = active
            .as_mut()
            .filter(|s| s.token == token)
            .ok_or("cancelled")?;
        let bytes = session
            .part(index, asset)
            .inspect_err(|_| crate::log("warn", "reader.part_failed"))?;
        Ok(tauri::ipc::Response::new(bytes))
    })
    .await
    .map_err(|_| "invalid")?
}
#[tauri::command]
pub async fn reader_save(
    app: tauri::AppHandle,
    token: String,
    anchor: Anchor,
    fraction: f64,
    checkpoint: Checkpoint,
) -> Result<()> {
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<Reader>().save(
            &app.state::<Catalog>(),
            &token,
            anchor,
            fraction,
            checkpoint,
        )
    })
    .await
    .map_err(|_| "database")?
}
#[tauri::command]
pub async fn close_reader(app: tauri::AppHandle, token: Option<String>) -> Result<()> {
    if token.is_none() {
        app.state::<Reader>()
            .generation
            .fetch_add(1, Ordering::AcqRel);
    }
    tauri::async_runtime::spawn_blocking(move || {
        let reader = app.state::<Reader>();
        let mut active = reader.session.lock().map_err(|_| "cancelled")?;
        if token.is_none()
            || active
                .as_ref()
                .is_some_and(|s| Some(&s.token) == token.as_ref())
        {
            *active = None
        }
        Ok(())
    })
    .await
    .map_err(|_| "cancelled")?
}
#[cfg(all(test, windows))]
mod tests {
    use super::*;
    use crate::{database, storage::Native};
    use std::io::Cursor;
    use tempfile::tempdir;
    fn archive(entries: &[(&str, &str)]) -> File {
        let mut zip = zip::ZipWriter::new(tempfile::tempfile().unwrap());
        for (name, data) in entries {
            zip.start_file(*name, zip::write::SimpleFileOptions::default())
                .unwrap();
            zip.write_all(data.as_bytes()).unwrap();
        }
        zip.finish().unwrap()
    }
    #[test]
    fn rejects_archive_traversal_bombs_and_protected_content() {
        for key in [
            "../secret",
            "/secret",
            "dir/../x",
            "C:/secret",
            "META-INF/encryption.xml",
        ] {
            assert!(Archive::open(archive(&[(key, "x")])).is_err());
        }
        let mut zip = zip::ZipWriter::new(tempfile::tempfile().unwrap());
        zip.start_file(
            "huge",
            zip::write::SimpleFileOptions::default()
                .compression_method(zip::CompressionMethod::Deflated),
        )
        .unwrap();
        zip.write_all(&vec![0; 2 * 1024 * 1024]).unwrap();
        assert!(Archive::open(zip.finish().unwrap()).is_err());
        assert!(xml(b"<!DOCTYPE x [<!ENTITY x 'test'>]><x/>").is_err());
    }
    #[test]
    fn image_layout_reads_local_dimensions_without_requiring_valid_headers() {
        let mut zip = zip::ZipWriter::new(tempfile::tempfile().unwrap());
        zip.start_file("icon.jpg", zip::write::SimpleFileOptions::default())
            .unwrap();
        image::codecs::jpeg::JpegEncoder::new(&mut zip)
            .encode_image(&image::RgbImage::new(8, 19))
            .unwrap();
        zip.start_file("broken.png", zip::write::SimpleFileOptions::default())
            .unwrap();
        zip.write_all(b"broken").unwrap();
        let mut book = Archive::open(zip.finish().unwrap()).unwrap();
        assert_eq!(book.image_size(0), Some((8, 19)));
        assert_eq!(book.image_size(1), None);
        assert_eq!(book.image_size(2), None);
        assert!(!book.read("icon.jpg", true).unwrap().is_empty());
    }

    #[test]
    fn epub2_and_3_follow_the_spine_and_read_navigation() {
        for nav in [true, false] {
            let (item, toc) = if nav {
                (
                    r#"<item id="n" href="toc" properties="nav"/>"#,
                    r#"<nav><a href="two.xhtml">Second</a></nav>"#,
                )
            } else {
                (
                    r#"<item id="n" href="toc" media-type="application/x-dtbncx+xml"/>"#,
                    r#"<ncx><navPoint><navLabel><text>Second</text></navLabel><content src="two.xhtml"/></navPoint></ncx>"#,
                )
            };
            let opf = format!(
                r#"<package><manifest>{item}<item id="b" media-type="application/xhtml+xml" href="two.xhtml"/><item id="a" media-type="application/xhtml+xml" href="one.xhtml"/>
                <item id="style" media-type="text/css" href="css/main.css"/>
                <item id="outside" media-type="text/css" href="../../private.css"/>
                <item id="broken" media-type="text/css" href="absent.css"/>
                </manifest><spine><itemref idref="a"/><itemref idref="b"/></spine></package>"#
            );
            let file = archive(&[
                ("mimetype", "application/epub+zip"),
                (
                    "META-INF/container.xml",
                    r#"<container><rootfile full-path="Book/main.opf"/></container>"#,
                ),
                ("Book/main.opf", &opf),
                ("Book/toc", toc),
                ("Book/css/main.css", "p {text-indent: 1em}"),
                ("private.css", "unused"),
                ("Book/one.xhtml", "<p>First</p>"),
                ("Book/two.xhtml", "<p>Second</p>"),
            ]);
            let (mut src, sections) = prepare(file, "EPUB", 100).unwrap();
            assert_eq!(sections[1].title, "Second");
            let Source::Archive(ref mut zip) = src else {
                panic!()
            };
            assert_eq!(zip.read(&sections[0].key, false).unwrap(), b"<p>First</p>");
            assert_eq!(
                zip.styles(),
                [(
                    "Book/css/main.css".to_owned(),
                    "p {text-indent: 1em}".to_owned()
                )]
            );
        }
    }
    #[test]
    fn handles_text_and_comic_pages() {
        let chapters=fiction(b"<FictionBook><body><section><title><p>Sky</p></title><p>A <emphasis>short</emphasis> story.</p></section><section><title><p>Sea</p></title></section></body></FictionBook>").unwrap();
        assert_eq!(chapters.len(), 2);
        let Part::Text(text) = &chapters[0].part else {
            panic!()
        };
        assert!(text.contains("A short story."));
        let mut data = Cursor::new(Vec::new());
        image::RgbImage::new(32, 64)
            .write_to(&mut data, image::ImageFormat::Png)
            .unwrap();
        let mut zip = zip::ZipWriter::new(tempfile::tempfile().unwrap());
        zip.start_file("page1.png", zip::write::SimpleFileOptions::default())
            .unwrap();
        zip.write_all(data.get_ref()).unwrap();
        let (source, sections) = prepare(zip.finish().unwrap(), "CBZ", 100).unwrap();
        let mut session = Session {
            source,
            sections,
            token: id(),
            book: id(),
            file: id(),
        };
        assert_eq!(
            image::guess_format(&session.part(0, true).unwrap()).unwrap(),
            image::ImageFormat::Jpeg
        );
        assert!(session.part(1, true).is_err());
    }
    #[test]
    fn stored_anchors_survive_switching_books_and_changed_sources_are_rejected() {
        let dir = tempdir().unwrap();
        let cat = Catalog::new(dir.path().join("catalog.db"));
        let mut db = database::open(&cat.path).unwrap();
        database::migrate(&mut db).unwrap();
        db.execute("INSERT INTO libraries(id,name) VALUES('l','Shelf')", [])
            .unwrap();
        let reader = Reader::default();
        for key in ["a", "b"] {
            let path = dir.path().join(format!("{key}.txt"));
            let data = key.repeat(50000);
            std::fs::write(&path, &data).unwrap();
            let fp = Sha256::digest(data.as_bytes())
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect::<String>();
            db.execute("INSERT INTO books(id,library) VALUES(?,'l')", [key])
                .unwrap();
            db.execute("INSERT INTO editions VALUES(?1,?1,'')", [key])
                .unwrap();
            db.execute(
                "INSERT INTO files VALUES(?1,'l',?1,?2,'TXT',50000,'','','{}')",
                [key, &fp],
            )
            .unwrap();
            db.execute(
                "INSERT INTO sources VALUES(?1,'l',?2,'',0,0)",
                [key, path.to_str().unwrap()],
            )
            .unwrap();
            db.execute(
                "INSERT INTO file_references VALUES(?1,?2,?1,'','',0,50000,0,'')",
                [key, path.to_str().unwrap()],
            )
            .unwrap();
            let book = reader
                .open(&cat, &Native, key.into(), key.into(), 0)
                .unwrap();
            assert_eq!(book["sections"].as_array().unwrap().len(), 2);
            reader
                .save(
                    &cat,
                    book["token"].as_str().unwrap(),
                    Anchor {
                        key: "1".into(),
                        offset: 55,
                        ratio: 0.4,
                    },
                    0.7,
                    crate::activity::sample(),
                )
                .unwrap();
        }
        assert_eq!(
            reader
                .open(&cat, &Native, "a".into(), "a".into(), 0)
                .unwrap()["anchor"]["offset"],
            55
        );
        assert!(
            reader
                .open(&cat, &Native, "a".into(), "a".into(), 1)
                .is_err()
        );
        std::fs::write(dir.path().join("a.txt"), "replacement").unwrap();
        assert_eq!(
            reader
                .open(&cat, &Native, "a".into(), "a".into(), 0)
                .unwrap_err(),
            "changed"
        );
    }
}
