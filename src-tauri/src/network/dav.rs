use super::*;
use base64::prelude::*;
use percent_encoding::percent_decode_str;
use roxmltree::{Document, Node, ParsingOptions};
use ureq::{Agent, http::Request};

pub(super) struct Dav {
    pub(super) agent: Agent,
    root: Url,
    auth: Option<String>,
}

impl Dav {
    pub(super) fn new(config: &Config) -> Result<Self> {
        let mut root = config.url("https")?;
        {
            let mut path = root.path_segments_mut().map_err(|_| BAD)?;
            path.pop_if_empty();
            if config.provider == Kind::Nextcloud {
                path.extend(["remote.php", "dav", "files", &config.user]);
            }
            path.extend(config.path.split('/').filter(|v| !v.is_empty()))
                .push("");
        }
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
        })
    }

    fn request(&self, location: &str, list: bool) -> Result<ureq::http::Response<ureq::Body>> {
        let url = Url::parse(location).map_err(|_| LIST)?;
        if !url.as_str().starts_with(self.root.as_str())
            || url.query().is_some()
            || url.fragment().is_some()
        {
            return Err(LIST);
        }
        let mut req = Request::builder()
            .method(if list { "PROPFIND" } else { "GET" })
            .uri(location);
        if let Some(auth) = &self.auth {
            req = req.header("Authorization", auth)
        }
        let data: &[u8] = if list {
            req = req
                .header("Depth", "1")
                .header("Content-Type", "application/xml; charset=utf-8");
            br#"<?xml version="1.0"?><d:propfind xmlns:d="DAV:"><d:prop><d:resourcetype/><d:getetag/><d:getlastmodified/><d:getcontentlength/></d:prop></d:propfind>"#
        } else {
            b""
        };
        let response = self
            .agent
            .run(req.body(data).map_err(|_| BAD)?)
            .map_err(|e| match e {
                ureq::Error::Rustls(_) | ureq::Error::Tls(_) => Failure("networkTls"),
                ureq::Error::Io(err) if err.get_ref().is_some_and(|e| e.is::<rustls::Error>()) => {
                    Failure("networkTls")
                }
                _ => IO,
            })?;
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
    fn list(&mut self, location: &str) -> Result<Vec<Entry>> {
        let mut response = self.request(location, true)?;
        parse(
            &Url::parse(location).map_err(|_| LIST)?,
            &listing(response.body_mut().as_reader())?,
        )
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
            nodes_limit: 120_000,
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
        if entries.len() >= PAGE_LIMIT || !names.insert(name.clone()) {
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
