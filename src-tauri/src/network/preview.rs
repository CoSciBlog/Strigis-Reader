//! Read only enough remote data to render a jacket. No book cache files, reading
//! positions or identifiers are created during a preview.
use super::{Entry, Folder, Result, Transfer, supported};
use crate::{formats, log};
use std::io::{self, Read, Seek, SeekFrom};
use std::time::{Duration, Instant};

pub(super) fn sidecar(items: &[Entry], name: &str) -> Option<Entry> {
    let (stem, _) = name.rsplit_once('.')?;
    let single = items
        .iter()
        .filter(|e| !e.directory && supported(&e.name))
        .count()
        == 1;
    items
        .iter()
        .filter_map(|e| {
            let (base, ext) = e.name.rsplit_once('.')?;
            if e.directory
                || !matches!(
                    ext.to_ascii_lowercase().as_str(),
                    "jpeg" | "jpg" | "png" | "webp" | "gif"
                )
            {
                return None;
            }
            let priority = if base == name {
                0
            } else if base == stem {
                1
            } else if single && base.eq_ignore_ascii_case("cover") {
                2
            } else {
                return None;
            };
            Some((priority, e))
        })
        .min_by_key(|(priority, _)| *priority)
        .map(|(_, e)| e.clone())
}

pub(super) fn thumbnail(
    provider: &mut dyn Folder,
    item: &Entry,
    image: Option<&Entry>,
    format: &str,
) -> Result<Option<Vec<u8>>> {
    if let Some(image) = image {
        let mut bytes = Vec::new();
        let mut remaining = formats::IMAGE_LIMIT;
        let result = Transfer::new(&mut bytes, &|| false, &mut remaining, image.size)
            .and_then(|mut t| provider.fetch(&image.locator, &mut t));
        if result.is_ok()
            && let Some(jpeg) = formats::thumbnail(&bytes)
        {
            return Ok(Some(jpeg));
        }
        log("warn", "cover.failed");
    }
    match provider.server_preview(item) {
        Ok(Some(bytes)) => {
            if let Some(jpeg) = formats::thumbnail(&bytes) {
                return Ok(Some(jpeg));
            }
        }
        Err(_) => log("warn", "cover.failed"),
        Ok(None) => {}
    }
    if !matches!(format, "EPUB" | "CBZ")
        || item.size <= 1024
        || item.size > super::FILE_LIMIT as i64
    {
        return Ok(None);
    }
    let mut reader = Ranges::new(provider, item);
    let result = formats::archive(&mut reader)
        .and_then(|p| p.cover)
        .and_then(|b| formats::thumbnail(&b));
    if let Some(error) = reader.error {
        return Err(error);
    }
    Ok(result)
}

// ZIP performs many small reads and seeks. Buffer contiguous reads in growing
// windows and retain already fetched regions for central-directory lookups.
struct Ranges<'a> {
    provider: &'a mut dyn Folder,
    item: &'a Entry,
    pos: u64,
    chunks: Vec<(u64, Vec<u8>)>,
    remaining: u64,
    started: Instant,
    error: Option<super::Failure>,
}
impl<'a> Ranges<'a> {
    fn new(provider: &'a mut dyn Folder, item: &'a Entry) -> Self {
        Self {
            provider,
            item,
            pos: 0,
            chunks: Vec::new(),
            remaining: (item.size as u64 - 1).min(10 * 1024 * 1024),
            started: Instant::now(),
            error: None,
        }
    }
}
impl Seek for Ranges<'_> {
    fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
        let size = self.item.size as u64;
        self.pos = match pos {
            SeekFrom::Start(n) => Some(n),
            SeekFrom::Current(n) => self.pos.checked_add_signed(n),
            SeekFrom::End(n) => size.checked_add_signed(n),
        }
        .filter(|&p| p <= size)
        .ok_or(io::ErrorKind::InvalidInput)?;
        Ok(self.pos)
    }
}
impl Read for Ranges<'_> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let size = self.item.size as u64;
        if buf.is_empty() || self.pos == size {
            return Ok(0);
        }
        let mut end = size;
        let mut window = (size / 16).clamp(128, 8192);
        for (start, bytes) in &self.chunks {
            if *start > self.pos {
                end = end.min(*start);
                continue;
            }
            let offset = (self.pos - start) as usize;
            if offset < bytes.len() {
                let n = buf.len().min(bytes.len() - offset);
                buf[..n].copy_from_slice(&bytes[offset..offset + n]);
                self.pos += n as u64;
                return Ok(n);
            }
            if offset == bytes.len() {
                window = window.max(2 * bytes.len() as u64);
            }
        }
        if self.error.is_some()
            || self.remaining == 0
            || self.chunks.len() >= 64
            || self.started.elapsed() > Duration::from_secs(30)
        {
            return Err(io::ErrorKind::InvalidData.into());
        }
        let len = window
            .max(buf.len() as u64)
            .min(512 * 1024)
            .min(end - self.pos)
            .min(self.remaining);
        let mut bytes = vec![0; len as usize];
        if let Err(e) = self.provider.range(self.item, self.pos, &mut bytes) {
            self.error = Some(e);
            return Err(io::ErrorKind::InvalidData.into());
        }
        self.remaining -= len;
        let n = buf.len().min(bytes.len());
        buf[..n].copy_from_slice(&bytes[..n]);
        self.chunks.push((self.pos, bytes));
        self.pos += n as u64;
        Ok(n)
    }
}
