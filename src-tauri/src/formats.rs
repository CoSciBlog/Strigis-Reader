use base64::prelude::*;
use roxmltree::{Document, Node, ParsingOptions};
use serde::{Deserialize, Serialize};
use std::io::{Cursor, Read, Seek, SeekFrom};
use std::path::Path;
use zip::ZipArchive;

const MIB: u64 = 1024 * 1024;
pub const IMAGE_LIMIT: u64 = 8 * MIB;
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Metadata {
    pub title: String,
    pub author: String,
    pub series: String,
    pub number: String,
    pub description: String,
    pub language: String,
    pub publisher: String,
    pub date: String,
    pub identifier: String,
    pub genres: String,
    pub tags: String,
    pub custom: String,
}
impl Metadata {
    pub fn valid(&self) -> bool {
        !self.title.trim().is_empty() && serde_json::to_vec(self).is_ok_and(|v| v.len() <= 65536)
    }
}
pub struct Publication {
    pub format: &'static str,
    pub data: Metadata,
    pub cover: Option<Vec<u8>>,
}
pub trait MetadataProvider {
    fn inspect(&self, file: &mut std::fs::File, name: &str) -> Result<Publication, &'static str>;
}
pub struct Embedded;

pub fn thumbnail(bytes: &[u8]) -> Option<Vec<u8>> {
    if bytes.len() as u64 > IMAGE_LIMIT {
        return None;
    }
    let mut reader = image::ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .ok()?;
    let mut limits = image::Limits::default();
    limits.max_alloc = Some(64 * MIB);
    limits.max_image_width = Some(8192);
    limits.max_image_height = Some(8192);
    reader.limits(limits);
    let rgb = reader.decode().ok()?.thumbnail(240, 360).to_rgb8();
    let mut out = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 82)
        .encode_image(&rgb)
        .ok()?;
    (out.len() <= 262144).then_some(out)
}

fn bounded(r: impl Read, max: u64) -> Option<Vec<u8>> {
    let mut buf = Vec::new();
    r.take(max + 1).read_to_end(&mut buf).ok()?;
    (buf.len() as u64 <= max).then_some(buf)
}
fn xml(data: &[u8]) -> Option<Document<'_>> {
    Document::parse_with_options(
        std::str::from_utf8(data).ok()?,
        ParsingOptions {
            nodes_limit: 120000,
            ..Default::default()
        },
    )
    .ok()
}
fn text(n: Node, key: &str) -> String {
    n.descendants()
        .find(|x| x.tag_name().name() == key)
        .and_then(|x| x.text())
        .unwrap_or_default()
        .trim()
        .chars()
        .take(4096)
        .collect()
}
fn many(n: Node, key: &str) -> String {
    n.descendants()
        .filter(|x| x.tag_name().name() == key)
        .filter_map(|x| x.text())
        .take(32)
        .collect::<Vec<_>>()
        .join(", ")
        .chars()
        .take(4096)
        .collect()
}
fn attr(n: Node, key: &str) -> String {
    n.attribute(key)
        .unwrap_or_default()
        .chars()
        .take(256)
        .collect()
}
fn entry<R: Read + Seek>(zip: &mut ZipArchive<R>, name: &str, max: u64) -> Option<Vec<u8>> {
    let file = zip.by_name(name).ok()?;
    if file.size() > max {
        return None;
    }
    bounded(file, max)
}

pub(crate) fn archive<R: Read + Seek>(file: &mut R) -> Option<Publication> {
    // Bound central directory allocation before opening ZIP. Reject ZIP64 and split archives.
    let size = file.seek(SeekFrom::End(0)).ok()?;
    // Most archives have no comment. Keep the first seek small for range readers.
    file.seek(SeekFrom::Start(size.saturating_sub(1024))).ok()?;
    let mut buf = bounded(&mut *file, 1024)?;
    if size > 1024 && !buf.windows(4).any(|v| v == b"PK\x05\x06") {
        file.seek(SeekFrom::Start(size.saturating_sub(65557)))
            .ok()?;
        buf = bounded(&mut *file, 65557)?;
    }
    let end = &buf[buf.windows(4).rposition(|v| v == b"PK\x05\x06")?..];
    if end.get(4..8)? != [0; 4]
        || u16::from_le_bytes(end.get(10..12)?.try_into().ok()?) > 20000
        || u32::from_le_bytes(end.get(12..16)?.try_into().ok()?) > 8 * 1024 * 1024
    {
        return None;
    }
    file.rewind().ok()?;
    let mut z = ZipArchive::new(file).ok()?;
    let mut names = z
        .file_names()
        .map(|n| n.map(|s| s.into_owned()))
        .collect::<Result<Vec<_>, _>>()
        .ok()?;
    if names
        .iter()
        .any(|s| s == "META-INF/container.xml" || s == "mimetype")
    {
        if entry(&mut z, "mimetype", 128)? != b"application/epub+zip" {
            return None;
        }
        let container = entry(&mut z, "META-INF/container.xml", MIB)?;
        let doc = xml(&container)?;
        let path = doc.descendants().find_map(|n| n.attribute("full-path"))?;
        let package = entry(&mut z, path, 2 * MIB)?;
        let doc = xml(&package)?;
        let meta = doc.descendants().find(|n| n.has_tag_name("metadata"))?;
        let property = |key: &str| {
            meta.descendants()
                .find(|n| n.attribute("name") == Some(key))
                .map(|n| attr(n, "content"))
                .unwrap_or_default()
        };
        let cover_id = property("cover");
        let cover = doc
            .descendants()
            .find(|n| {
                n.has_tag_name("item")
                    && (n
                        .attribute("properties")
                        .is_some_and(|s| s.split_whitespace().any(|v| v == "cover-image"))
                        || n.attribute("id") == Some(&cover_id))
            })
            .and_then(|n| n.attribute("href"))
            .and_then(|href| {
                let name = crate::reader::archive_path(path, href)?;
                entry(&mut z, &name, IMAGE_LIMIT)
            });
        let data = Metadata {
            title: text(meta, "title"),
            author: many(meta, "creator"),
            identifier: text(meta, "identifier"),
            publisher: text(meta, "publisher"),
            language: text(meta, "language"),
            description: text(meta, "description"),
            date: text(meta, "date"),
            genres: many(meta, "subject"),
            series: property("calibre:series"),
            number: property("calibre:series_index"),
            ..Default::default()
        };
        return Some(Publication {
            format: "EPUB",
            data,
            cover,
        });
    }
    names.sort();
    let page = names.iter().find(|s| {
        matches!(
            extension(s).as_str(),
            "png" | "jpg" | "jpeg" | "gif" | "webp"
        )
    })?;
    let bytes = entry(&mut z, page, IMAGE_LIMIT)?;
    let (width, height) = image::ImageReader::new(Cursor::new(&bytes))
        .with_guessed_format()
        .ok()?
        .into_dimensions()
        .ok()?;
    if width == 0 || height == 0 {
        return None;
    }
    let mut data = Metadata::default();
    if let Some(info) = entry(&mut z, "ComicInfo.xml", MIB) {
        if let Some(doc) = xml(&info) {
            let n = doc.root_element();
            data = Metadata {
                title: text(n, "Title"),
                author: text(n, "Writer"),
                series: text(n, "Series"),
                number: text(n, "Number"),
                description: text(n, "Summary"),
                language: text(n, "LanguageISO"),
                publisher: text(n, "Publisher"),
                date: text(n, "Year"),
                genres: text(n, "Genre"),
                tags: text(n, "Tags"),
                identifier: text(n, "GTIN"),
                ..Default::default()
            };
        } else {
            crate::log("warn", "metadata.invalid")
        }
    }
    Some(Publication {
        format: "CBZ",
        data,
        cover: Some(bytes),
    })
}

fn fb2(bytes: &[u8]) -> Option<Publication> {
    let doc = xml(bytes)?;
    if !doc.root_element().has_tag_name("FictionBook") {
        return None;
    }
    let info = doc.descendants().find(|n| n.has_tag_name("title-info"))?;
    let mut data = Metadata {
        title: text(info, "book-title"),
        language: text(info, "lang"),
        date: text(info, "date"),
        genres: many(info, "genre"),
        publisher: text(doc.root(), "publisher"),
        identifier: text(doc.root(), "isbn"),
        ..Default::default()
    };
    data.author = info
        .children()
        .filter(|n| n.has_tag_name("author"))
        .take(16)
        .map(|a| {
            ["first-name", "middle-name", "last-name", "nickname"]
                .map(|k| text(a, k))
                .into_iter()
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join(" ")
        })
        .collect::<Vec<_>>()
        .join(", ");
    if let Some(n) = info.children().find(|n| n.has_tag_name("sequence")) {
        data.series = attr(n, "name");
        data.number = attr(n, "number")
    }
    if let Some(n) = info.children().find(|n| n.has_tag_name("annotation")) {
        data.description = many(n, "p")
    }
    let cover = info
        .descendants()
        .find(|n| n.has_tag_name("coverpage"))
        .and_then(|n| n.descendants().find(|n| n.has_tag_name("image")))
        .and_then(|n| n.attributes().find(|a| a.name() == "href"))
        .and_then(|a| a.value().strip_prefix('#'))
        .and_then(|id| {
            doc.descendants()
                .find(|n| n.has_tag_name("binary") && n.attribute("id") == Some(id))
        })
        .and_then(|n| n.text())
        .and_then(|v| {
            BASE64_STANDARD
                .decode(v.split_whitespace().collect::<String>())
                .ok()
        });
    Some(Publication {
        format: "FB2",
        data,
        cover,
    })
}

fn be(buf: &[u8], off: usize) -> Option<usize> {
    Some(u32::from_be_bytes(buf.get(off..off.checked_add(4)?)?.try_into().ok()?) as usize)
}
fn mobi(b: &[u8]) -> Option<Publication> {
    let count = u16::from_be_bytes(b.get(76..78)?.try_into().ok()?) as usize;
    let offset = |i: usize| if i <= count { be(b, 78 + i * 8) } else { None };
    let start = offset(0)?;
    if count < 2 || start < 78 + count * 8 {
        return None;
    }
    let r = b.get(start..offset(1)?)?;
    if r.get(12..14)? != [0, 0] || r.get(16..20)? != b"MOBI" {
        return None;
    }
    let format = if be(r, 36)? >= 8 { "AZW3" } else { "MOBI" };
    let name = be(r, 84)?;
    let mut data = Metadata {
        title: String::from_utf8_lossy(r.get(name..name.checked_add(be(r, 88)?.min(4096))?)?)
            .into_owned(),
        ..Default::default()
    };
    let mut cover = None;
    let mut pos = 16usize.checked_add(be(r, 20)?)?;
    if r.get(pos..)?.starts_with(b"EXTH") {
        let fields = be(r, pos + 8)?.min(1024);
        pos += 12;
        for _ in 0..fields {
            let code = be(r, pos)?;
            let end = pos.checked_add(be(r, pos + 4)?)?;
            let raw = r.get(pos + 8..end)?;
            let value = String::from_utf8_lossy(&raw[..raw.len().min(4096)]).into_owned();
            match code {
                100 => data.author = value,
                101 => data.publisher = value,
                103 => data.description = value,
                104 => data.identifier = value,
                105 => data.genres = value,
                106 => data.date = value,
                503 => data.title = value,
                524 => data.language = value,
                201 => {
                    if let Some(i) = be(r, 108)?.checked_add(be(raw, 0)?).filter(|i| *i < count) {
                        cover = offset(i)
                            .and_then(|p| b.get(p..offset(i + 1).unwrap_or(b.len()).min(b.len())))
                            .filter(|v| v.len() as u64 <= IMAGE_LIMIT)
                            .map(Vec::from);
                    }
                }
                _ => {}
            }
            pos = end;
        }
    }
    Some(Publication {
        format,
        data,
        cover,
    })
}
fn extension(name: &str) -> String {
    Path::new(name)
        .extension()
        .unwrap_or_default()
        .to_string_lossy()
        .to_ascii_lowercase()
}
fn parse(f: &mut std::fs::File, ext: &str) -> Option<Publication> {
    f.rewind().ok()?;
    let len = f.metadata().ok()?.len();
    let head = bounded((&mut *f).take(65536), 65536)?;
    if head.starts_with(b"PK\x03\x04") {
        return archive(f);
    }
    if head.starts_with(b"%PDF-") {
        f.seek(SeekFrom::Start(len.saturating_sub(MIB))).ok()?;
        let tail = bounded(f, MIB)?;
        let s = String::from_utf8_lossy(&tail);
        let (_, trailer) = s.rsplit_once("startxref")?;
        let (offset, _) = trailer.split_once("%%EOF")?;
        if offset.trim().parse::<u64>().ok()? >= len
            || s.contains("/Encrypt ")
            || !matches!(head.get(5..8)?, [b'1' | b'2', b'.', b'0'..=b'9'])
        {
            return None;
        }
        let field = |key: &str| {
            s.rsplit_once(key)
                .and_then(|(_, v)| v.trim_start().strip_prefix('('))
                .and_then(|v| v.split_once(')'))
                .map(|(v, _)| v.chars().take(4096).collect())
                .unwrap_or_default()
        };
        return Some(Publication {
            format: "PDF",
            data: Metadata {
                title: field("/Title"),
                author: field("/Author"),
                tags: field("/Keywords"),
                description: field("/Subject"),
                date: field("/CreationDate"),
                ..Default::default()
            },
            cover: None,
        });
    }
    f.rewind().ok()?;
    if head.get(60..68) == Some(b"BOOKMOBI") {
        return mobi(&bounded(f.take(12 * MIB), 12 * MIB)?);
    }
    if ext == "fb2" || head.windows(12).any(|s| s == b"<FictionBook") {
        return fb2(&bounded(f, 16 * MIB)?);
    }
    if ext == "txt" && !head.contains(&0) {
        let valid = match std::str::from_utf8(&head) {
            Ok(s) => s,
            Err(e) if e.error_len().is_none() && len > 65536 => {
                std::str::from_utf8(&head[..e.valid_up_to()]).ok()?
            }
            _ => return None,
        };
        if !valid.trim().is_empty() {
            return Some(Publication {
                format: "TXT",
                data: Metadata::default(),
                cover: None,
            });
        }
    }
    None
}
impl MetadataProvider for Embedded {
    fn inspect(&self, f: &mut std::fs::File, name: &str) -> Result<Publication, &'static str> {
        let ext = extension(name);
        let mut book = parse(f, &ext).ok_or(
            if matches!(
                ext.as_str(),
                "txt" | "pdf" | "epub" | "cbz" | "mobi" | "azw3" | "fb2"
            ) {
                "invalid"
            } else {
                "unsupported"
            },
        )?;
        if book.data.title.trim().is_empty() {
            book.data.title = Path::new(name)
                .file_stem()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned()
        }
        if !book.data.valid() {
            return Err("invalid");
        }
        Ok(book)
    }
}
