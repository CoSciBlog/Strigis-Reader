use super::*;
use base64::prelude::*;
use percent_encoding::percent_decode_str;
use roxmltree::{Document, Node, ParsingOptions};
use ureq::{Agent, http::Request};

pub(super) struct Dav {
    pub(super) agent: Agent,
    root: Url,
    auth: Option<String>,
    preview: Option<(Url, String)>,
}

impl Config {
    pub(crate) fn dav_folder(&self) -> Result<Url> {
        self.validate()?;
        if !matches!(self.provider, Kind::Nextcloud | Kind::Webdav) {
            return Err(BAD);
        }
        let mut root = self.url("https")?;
        {
            let mut path = root.path_segments_mut().map_err(|_| BAD)?;
            path.pop_if_empty();
            if self.provider == Kind::Nextcloud {
                path.extend(["remote.php", "dav", "files", &self.user]);
            }
            path.extend(self.path.split('/').filter(|v| !v.is_empty()))
                .push("");
        }
        Ok(root)
    }
}

impl Dav {
    // Explicit destination picker action only. Library scans remain read-only.
    pub(super) fn create_folder(&self, name: &str) -> Result<()> {
        if component(name).is_err() || name.trim() != name || name.contains(['?', '#']) {
            return Err(Failure("folderName"));
        }
        let mut target = self.root.clone();
        target
            .path_segments_mut()
            .map_err(|_| BAD)?
            .pop_if_empty()
            .push(name)
            .push("");
        let request = Request::builder().method("MKCOL").uri(target.as_str());
        match self.send(request, &[])?.status().as_u16() {
            201 => Ok(()),
            401 => Err(AUTH),
            403 | 423 => Err(Failure("folderDenied")),
            405 | 412 => Err(Failure("folderExists")),
            404 | 409 => Err(LIST),
            507 => Err(Failure("folderSpace")),
            _ => Err(Failure("folderCreate")),
        }
    }

    pub(super) fn new(config: &Config) -> Result<Self> {
        let root = config.dav_folder()?;
        let preview = if config.provider == Kind::Nextcloud {
            let mut url = config.url("https")?;
            url.path_segments_mut()
                .map_err(|_| BAD)?
                .pop_if_empty()
                .extend(["index.php", "core", "preview.png"]);
            Some((url, config.path.trim_matches('/').to_owned()))
        } else {
            None
        };
        let auth = (!config.user.is_empty()).then(|| {
            format!(
                "Basic {}",
                BASE64_STANDARD.encode(format!("{}:{}", config.user, config.password))
            )
        });
        Ok(Self {
            agent: crate::sync::dav::agent(90),
            root,
            auth,
            preview,
        })
    }

    fn checked(&self, location: &str) -> Result<Url> {
        let url = Url::parse(location).map_err(|_| LIST)?;
        if !url.as_str().starts_with(self.root.as_str())
            || url.query().is_some()
            || url.fragment().is_some()
        {
            return Err(LIST);
        }
        Ok(url)
    }

    fn send(
        &self,
        mut req: ureq::http::request::Builder,
        data: &[u8],
    ) -> Result<ureq::http::Response<ureq::Body>> {
        if let Some(auth) = &self.auth {
            req = req.header("Authorization", auth)
        }
        self.agent
            .run(req.body(data).map_err(|_| BAD)?)
            .map_err(|e| match e {
                ureq::Error::Rustls(_) | ureq::Error::Tls(_) => Failure("networkTls"),
                ureq::Error::Io(err) if err.get_ref().is_some_and(|e| e.is::<rustls::Error>()) => {
                    Failure("networkTls")
                }
                _ => IO,
            })
    }

    fn request(&self, location: &str, list: bool) -> Result<ureq::http::Response<ureq::Body>> {
        self.checked(location)?;
        let mut req = Request::builder()
            .method(if list { "PROPFIND" } else { "GET" })
            .uri(location);
        let data: &[u8] = if list {
            req = req
                .header("Depth", "1")
                .header("Content-Type", "application/xml; charset=utf-8");
            br#"<?xml version="1.0"?><d:propfind xmlns:d="DAV:"><d:prop><d:resourcetype/><d:getetag/><d:getlastmodified/><d:getcontentlength/></d:prop></d:propfind>"#
        } else {
            b""
        };
        let response = self.send(req, data)?;
        match (list, response.status().as_u16()) {
            (true, 207) | (false, 200) => Ok(response),
            (_, 401 | 403) => Err(AUTH),
            (_, 404) => Err(LIST),
            _ => Err(IO),
        }
    }
}

impl Folder for Dav {
    fn root(&self) -> String {
        self.root.to_string()
    }
    // DAV locators are paths. Avoid listing each ancestor for every jacket.
    fn directory(&self, folder: &str) -> Result<Option<String>> {
        let mut url = self.root.clone();
        {
            let mut path = url.path_segments_mut().map_err(|_| BAD)?;
            path.pop_if_empty();
            for name in folder.split_terminator('/') {
                component(name)?;
                path.push(name);
            }
            path.push("");
        }
        Ok(Some(url.into()))
    }
    fn list(&mut self, location: &str) -> Result<Vec<Entry>> {
        let mut response = self.request(location, true)?;
        parse(
            &Url::parse(location).map_err(|_| LIST)?,
            &listing(response.body_mut().as_reader())?,
        )
    }
    fn range(&mut self, item: &Entry, offset: u64, buf: &mut [u8]) -> Result<()> {
        self.checked(&item.locator)?;
        let end = offset + buf.len() as u64 - 1;
        let req = Request::builder()
            .uri(&item.locator)
            .header("Accept-Encoding", "identity")
            .header("Range", format!("bytes={offset}-{end}"));
        let mut response = self.send(req, &[])?;
        // Never consume an entire book if the server ignores Range.
        let expected = format!("bytes {offset}-{end}/{}", item.size);
        if response.status() != 206
            || response
                .headers()
                .get("Content-Range")
                .and_then(|v| v.to_str().ok())
                != Some(expected.as_str())
        {
            return Err(IO);
        }
        if item.stamp != 0
            && let Some(tag) = response.headers().get("ETag").and_then(|v| v.to_str().ok())
            && stamp(tag) != item.stamp
        {
            return Err(Failure("changed"));
        }
        response.body_mut().as_reader().read_exact(buf)?;
        Ok(())
    }

    fn server_preview(&self, item: &Entry) -> Result<Option<Vec<u8>>> {
        let Some((endpoint, base)) = &self.preview else {
            return Ok(None);
        };
        let checked = self.checked(&item.locator)?;
        let parts = segments(&checked)?;
        let relative = parts
            .get(segments(&self.root)?.len()..)
            .ok_or(LIST)?
            .join("/");
        let file = if base.is_empty() {
            format!("/{relative}")
        } else {
            format!("/{base}/{relative}")
        };
        let mut url = endpoint.clone();
        url.query_pairs_mut().extend_pairs([
            ("file", file.as_str()),
            ("x", "240"),
            ("y", "360"),
            ("a", "true"),
            ("forceIcon", "0"),
            ("mimeFallback", "0"),
        ]);
        let mut response = self.send(Request::builder().uri(url.as_str()), &[])?;
        if response.status() == 404 {
            return Ok(None);
        }
        if response.status() != 200
            || !response
                .headers()
                .get("Content-Type")
                .is_some_and(|v| v.as_bytes().starts_with(b"image/"))
        {
            return Err(IO);
        }
        let mut data = Vec::new();
        let limit = 1024 * 1024;
        response
            .body_mut()
            .as_reader()
            .take(limit + 1)
            .read_to_end(&mut data)?;
        if data.len() as u64 > limit {
            return Err(LIMIT);
        }
        Ok(Some(data))
    }

    fn fetch(&mut self, location: &str, transfer: &mut Transfer<'_>) -> Result<()> {
        transfer.receive(self.request(location, false)?.body_mut().as_reader())
    }
}

fn child<'a, 'b>(node: Node<'a, 'b>, name: &str) -> Option<Node<'a, 'b>> {
    node.children().find(|n| n.has_tag_name(("DAV:", name)))
}
fn segments(url: &Url) -> Result<Vec<String>> {
    url.path()
        .trim_matches('/')
        .split('/')
        .filter(|part| !part.is_empty())
        .map(|part| {
            let name = percent_decode_str(part)
                .decode_utf8()
                .map_err(|_| LIST)?
                .into_owned();
            component(&name)?;
            Ok(name)
        })
        .collect()
}

fn parse(base: &Url, xml: &str) -> Result<Vec<Entry>> {
    let doc = Document::parse_with_options(
        xml,
        ParsingOptions {
            nodes_limit: 1_500_000,
            ..Default::default()
        },
    )
    .map_err(|_| LIST)?;
    let root = doc.root_element();
    if !root.has_tag_name(("DAV:", "multistatus")) {
        return Err(LIST);
    }
    let parent = segments(base)?;
    let mut entries = Vec::new();
    let mut names = std::collections::HashSet::new();
    let mut found = false;
    for response in root
        .children()
        .filter(|n| n.has_tag_name(("DAV:", "response")))
    {
        let href = child(response, "href").and_then(|n| n.text()).ok_or(LIST)?;
        if href.len() > 8192 || href.contains('\\') || href.chars().any(char::is_control) {
            return Err(LIST);
        }
        let url = base.join(href).map_err(|_| LIST)?;
        if url.origin() != base.origin()
            || !url.username().is_empty()
            || url.password().is_some()
            || url.fragment().is_some()
            || url.query().is_some()
        {
            return Err(LIST);
        }
        let path = segments(&url)?;
        let prop = response
            .children()
            .filter(|n| n.has_tag_name(("DAV:", "propstat")))
            .filter(|n| {
                child(*n, "status")
                    .and_then(|s| s.text())
                    .and_then(|s| s.split_whitespace().nth(1))
                    == Some("200")
            })
            .filter_map(|s| child(s, "prop"))
            .find(|n| child(*n, "resourcetype").is_some())
            .ok_or(LIST)?;
        let directory = child(prop, "resourcetype")
            .and_then(|n| child(n, "collection"))
            .is_some();
        if path == parent && directory {
            found = true;
            continue;
        }
        if path.len() != parent.len() + 1 || !path.starts_with(&parent) {
            return Err(LIST);
        }
        let name = path.last().ok_or(LIST)?.clone();
        if !names.insert(name.clone()) {
            return Err(LIST);
        }
        if entries.len() >= PAGE_LIMIT {
            return Err(LIMIT);
        }
        // Reconstruct from a single checked component. Never follow a server-supplied URL.
        let mut item = base.clone();
        {
            let mut p = item.path_segments_mut().map_err(|_| LIST)?;
            p.pop_if_empty().push(&name);
            if directory {
                p.push("");
            }
        }
        let text = |key| child(prop, key).and_then(|n| n.text());
        let revision = text("getetag")
            .or_else(|| text("getlastmodified"))
            .unwrap_or_default();
        let size = text("getcontentlength")
            .and_then(|s| s.parse::<i64>().ok())
            .filter(|&n| n >= 0)
            .unwrap_or(-1);
        entries.push(Entry {
            locator: item.to_string(),
            name,
            directory,
            size,
            stamp: stamp(revision),
        });
    }
    if !found {
        return Err(LIST);
    }
    Ok(entries)
}

#[test]
fn large_dav_directory_exceeds_previous_byte_entry_and_node_limits() {
    use std::fmt::Write;
    let base = Url::parse("https://cloud.invalid/shelf/").unwrap();
    let mut xml = String::from(r#"<multistatus xmlns="DAV:">"#);
    let padding = " ".repeat(260);
    for n in 0..=10_000 {
        let href = if n == 0 {
            "/shelf/".to_owned()
        } else {
            format!("book{n}.epub")
        };
        let resource = if n == 0 { "<collection/>" } else { "" };
        write!(xml, "<response><href>{href}</href><propstat><prop><resourcetype>{resource}</resourcetype><getetag>rev</getetag><getcontentlength>50</getcontentlength></prop><status>HTTP/1.1 200 OK</status></propstat>{padding}</response>").unwrap();
    }
    xml.push_str("</multistatus>");
    assert!(xml.len() > 4 * 1024 * 1024);
    let entries = parse(&base, &listing(xml.as_bytes()).unwrap()).unwrap();
    assert_eq!(entries.len(), 10_000);
    assert_eq!(entries.last().unwrap().name, "book10000.epub");
    assert_eq!(listing(std::io::repeat(0)).unwrap_err().0, "networkLimit");
}

#[test]
fn listing_accepts_only_direct_children_on_the_same_origin() {
    let base = Url::parse("https://cloud.invalid/shelf/").unwrap();
    let item = |href: &str| {
        format!(
            r#"<response><href>{href}</href><propstat>
        <prop><resourcetype><collection/></resourcetype></prop>
        <status>HTTP/1.1 200 OK</status></propstat></response>"#
        )
    };
    let entries = |href| {
        parse(
            &base,
            &format!(
                r#"<multistatus xmlns="DAV:">{}{}</multistatus>"#,
                item("/shelf/"),
                item(href)
            ),
        )
    };
    assert_eq!(entries("Books/").unwrap()[0].name, "Books");
    for href in [
        "https://other.invalid/shelf/Book",
        "../Private",
        "%2F",
        "%5c",
        "a/b/",
        "a?b",
        "a#frag",
        "//user@cloud.invalid/shelf/x",
    ] {
        assert!(entries(href).is_err());
    }
    assert!(parse(&base, "<!DOCTYPE a [<!ENTITY x 'test'>]><a>&x;</a>").is_err());
}
