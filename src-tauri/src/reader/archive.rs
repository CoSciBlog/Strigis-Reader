use super::{Part, Result, Section};
use std::{
    collections::{HashMap, HashSet},
    fs::File,
    io::{Read, Seek, SeekFrom},
};
use zip::ZipArchive;

const MIB: u64 = 1024 * 1024;
pub struct Archive {
    zip: ZipArchive<File>,
    pub images: Vec<String>,
    styles: Vec<String>,
}

fn safe(name: &str) -> bool {
    !name.is_empty()
        && name.len() < 2048
        && !name.starts_with('/')
        && !name.contains(['\\', ':', '\0'])
        && name
            .split('/')
            .all(|segment| segment != ".." && segment != ".")
}

pub(crate) fn resolve(base: &str, link: &str) -> Option<String> {
    let path = link.split(['#', '?']).next()?.replace("%20", " ");
    if path.starts_with('/') || path.contains([':', '\\']) {
        return None;
    }
    let mut parts: Vec<_> = base.split('/').collect();
    parts.pop();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            _ => parts.push(part),
        }
    }
    let name = parts.join("/");
    safe(&name).then_some(name)
}
fn raster(name: &str) -> bool {
    let ext = name.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
    matches!(ext.as_str(), "jpg" | "jpeg" | "png" | "webp" | "gif")
}
impl Archive {
    pub fn open(mut file: File) -> Result<Self> {
        let size = file.metadata().map_err(|_| "access")?.len();
        file.seek(SeekFrom::Start(size.saturating_sub(65557)))
            .map_err(|_| "access")?;
        let mut buf = Vec::new();
        file.read_to_end(&mut buf).map_err(|_| "access")?;
        let at = buf
            .windows(4)
            .rposition(|v| v == b"PK\x05\x06")
            .ok_or("invalid")?;
        let end = buf.get(at..at + 22).ok_or("invalid")?;
        if end[4..8] != [0; 4]
            || end[8..10] != end[10..12]
            || u16::from_le_bytes([end[10], end[11]]) > 10000
            || u32::from_le_bytes(end[12..16].try_into().unwrap()) > 8 * 1024 * 1024
            || at + 22 + usize::from(u16::from_le_bytes([end[20], end[21]])) != buf.len()
        {
            return Err("limit");
        }
        file.rewind().map_err(|_| "access")?;
        let mut zip = ZipArchive::new(file).map_err(|_| "invalid")?;
        if zip.len() > 10000 {
            return Err("limit");
        }
        let mut total = 0u64;
        let mut images = Vec::new();
        let mut names = HashSet::new();
        for i in 0..zip.len() {
            let f = zip.by_index(i).map_err(|_| "protected")?;
            let decoded = f.name().map_err(|_| "invalid")?;
            let name = decoded.as_ref();
            if !safe(name)
                || !names.insert(name.to_owned())
                || f.unix_mode()
                    .is_some_and(|mode| mode & 0o170000 == 0o120000)
            {
                return Err("invalid");
            }
            if name.eq_ignore_ascii_case("META-INF/encryption.xml") {
                return Err("protected");
            }
            total = total.saturating_add(f.size());
            if f.size() > 32 * MIB
                || total > 1024 * MIB
                || f.size()
                    > f.compressed_size()
                        .saturating_mul(250)
                        .saturating_add(256 * 1024)
            {
                return Err("limit");
            }
            if raster(name) && !name.starts_with("__MACOSX/") {
                images.push(name.to_owned())
            }
        }
        Ok(Self {
            zip,
            images,
            styles: Vec::new(),
        })
    }
    // Read only a bounded header for layout. Pixel decoding stays lazy and
    // uses the normal reader limits, including when a header is incomplete.
    pub fn image_size(&mut self, index: usize) -> Option<(u32, u32)> {
        let entry = self.zip.by_name(self.images.get(index)?).ok()?;
        let mut header = Vec::new();
        entry.take(64 * 1024).read_to_end(&mut header).ok()?;
        image::ImageReader::new(std::io::Cursor::new(header))
            .with_guessed_format()
            .ok()?
            .into_dimensions()
            .ok()
            .filter(|&(w, h)| (1..=8192).contains(&w) && (1..=8192).contains(&h))
    }

    pub fn read(&mut self, path: &str, image: bool) -> Result<Vec<u8>> {
        let file = self.zip.by_name(path).map_err(|_| "invalid")?;
        let limit = if image { 16 * MIB } else { 3 * MIB };
        let len = file.size();
        if len > limit {
            return Err("limit");
        }
        let mut data = Vec::new();
        file.take(limit + 1)
            .read_to_end(&mut data)
            .map_err(|_| "invalid")?;
        if data.len() as u64 != len {
            return Err("invalid");
        }
        Ok(data)
    }
    // Styles are optional. Only read manifest entries, and never let a
    // malformed stylesheet prevent the user from opening the text.
    pub fn styles(&mut self) -> Vec<(String, String)> {
        let mut budget = MIB;
        let mut result = Vec::new();
        for path in std::mem::take(&mut self.styles) {
            let Ok(size) = self.zip.by_name(&path).map(|file| file.size()) else {
                continue;
            };
            if size > 512 * 1024 || size > budget {
                continue;
            }
            budget -= size;
            if let Ok(data) = self.read(&path, false)
                && let Ok(css) = String::from_utf8(data)
            {
                result.push((path, css));
            }
        }
        result
    }

    pub fn epub(&mut self) -> Result<Vec<Section>> {
        if self.read("mimetype", false)? != b"application/epub+zip" {
            return Err("invalid");
        }
        let container = self.read("META-INF/container.xml", false)?;
        let root = super::xml(&container)?;
        let path = root
            .descendants()
            .find_map(|n| n.attribute("full-path"))
            .filter(|p| safe(p))
            .ok_or("invalid")?;
        let opf = self.read(path, false)?;
        let doc = super::xml(&opf)?;
        let mut items = HashMap::new();
        let mut nav = None;
        let mut ncx = None;
        for n in doc.descendants().filter(|n| n.has_tag_name("item")) {
            if let (Some(id), Some(href)) = (n.attribute("id"), n.attribute("href"))
                && let Some(key) = resolve(path, href)
            {
                let media = n.attribute("media-type").unwrap_or("");
                if media.eq_ignore_ascii_case("text/css")
                    && self.styles.len() < 64
                    && !self.styles.contains(&key)
                {
                    self.styles.push(key.clone());
                }
                if n.attribute("properties")
                    .is_some_and(|v| v.split_whitespace().any(|s| s == "nav"))
                {
                    nav = Some(key.clone())
                }
                if media == "application/x-dtbncx+xml" {
                    ncx = Some(key.clone())
                }
                items.insert(id, (key, media));
            }
        }
        let mut labels = HashMap::new();
        for source in [nav, ncx].into_iter().flatten() {
            if let Ok(bytes) = self.read(&source, false)
                && let Ok(toc) = super::xml(&bytes)
            {
                for n in toc
                    .descendants()
                    .filter(|n| n.has_tag_name("a") || n.has_tag_name("content"))
                    .take(4000)
                {
                    let target = n
                        .attribute("href")
                        .or_else(|| n.attribute("src"))
                        .and_then(|href| resolve(&source, href));
                    let title = if n.has_tag_name("a") {
                        n.descendants()
                            .find_map(|v| v.is_text().then(|| v.text()).flatten())
                    } else {
                        n.parent()
                            .and_then(|p| p.descendants().find(|c| c.has_tag_name("text")))
                            .and_then(|c| c.text())
                    };
                    if let (Some(key), Some(text)) = (target, title) {
                        labels
                            .entry(key)
                            .or_insert_with(|| text.trim().chars().take(180).collect::<String>());
                    }
                }
            }
        }
        let mut sections = Vec::new();
        for n in doc.descendants().filter(|n| n.has_tag_name("itemref")) {
            let (key, media) = items
                .get(n.attribute("idref").ok_or("invalid")?)
                .ok_or("invalid")?;
            if !matches!(*media, "application/xhtml+xml" | "text/html") {
                return Err("unsupported");
            }
            sections.push(Section {
                key: key.clone(),
                title: labels.get(key).cloned().unwrap_or_default(),
                part: Part::Entry,
            });
            if sections.len() > 3000 {
                return Err("limit");
            }
        }
        Ok(sections)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn package_links_stay_in_container() {
        assert_eq!(
            resolve("OPS/text/a.xhtml", "../cover%20one.jpg#i").as_deref(),
            Some("OPS/cover one.jpg")
        );
        for bad in [
            "../../../outside",
            "https://invalid.test/x",
            "C:\\private",
            "/absolute",
        ] {
            assert_eq!(resolve("OPS/a", bad), None)
        }
    }
}
