use super::*;
use roxmltree::{Document, Node, ParsingOptions};

#[derive(Default, Serialize)]
pub(super) struct Page {
    pub(super) title: String,
    pub(super) next: String,
    previous: String,
    pub search: String,
    pub(super) items: Vec<Item>,
}
#[derive(Default, Serialize)]
pub(super) struct Item {
    pub(super) title: String,
    pub(super) author: String,
    pub(super) summary: String,
    pub(super) detail: String,
    pub(super) browse: String,
    cover: String,
    pub(super) formats: Vec<Format>,
}
#[derive(Serialize)]
pub(super) struct Format {
    pub(super) format: String,
    pub(super) token: String,
}
struct Link<'a> {
    href: &'a str,
    mime: &'a str,
    rel: &'a str,
}
fn label(s: &str, n: usize) -> String {
    s.chars()
        .filter(|v| !v.is_control() && !matches!(v,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}'))
        .take(n)
        .collect::<String>()
        .trim()
        .to_owned()
}
fn text(v: &Value) -> &str {
    v.as_str()
        .or_else(|| v.as_object()?.values().find_map(Value::as_str))
        .unwrap_or_default()
}
fn title(v: &Value) -> String {
    label(text(v), 256)
}
fn format(mime: &str) -> Option<&'static str> {
    match mime.split(';').next()?.trim().to_ascii_lowercase().as_str() {
        "application/epub+zip" => Some("EPUB"),
        "application/pdf" => Some("PDF"),
        "application/vnd.comicbook+zip" | "application/x-cbz" => Some("CBZ"),
        "text/plain" => Some("TXT"),
        "application/x-fictionbook+xml" | "application/fb2+xml" => Some("FB2"),
        "application/x-mobipocket-ebook" => Some("MOBI"),
        "application/vnd.amazon.ebook" | "application/x-mobi8-ebook" => Some("AZW3"),
        _ => None,
    }
}
fn array(v: &Value) -> impl Iterator<Item = &Value> {
    v.as_array().into_iter().flatten()
}
fn links(v: &Value) -> Vec<Link<'_>> {
    let mut list = Vec::new();
    for link in array(v) {
        let Some(href) = link["href"].as_str() else {
            continue;
        };
        let mime = text(&link["type"]);
        for rel in array(&link["rel"])
            .filter_map(Value::as_str)
            .chain(link["rel"].as_str())
        {
            list.push(Link { href, mime, rel })
        }
    }
    list
}
fn xml_links<'a>(node: Node<'a, '_>) -> Vec<Link<'a>> {
    node.children()
        .filter(|n| n.has_tag_name("link"))
        .filter_map(|l| {
            Some(Link {
                href: l.attribute("href")?,
                mime: l.attribute("type").unwrap_or_default(),
                rel: l.attribute("rel").unwrap_or("alternate"),
            })
        })
        .collect()
}
fn xml_text(node: Node, key: &str, limit: usize) -> String {
    let Some(el) = node.children().find(|n| n.has_tag_name(key)) else {
        return String::new();
    };
    let raw = el
        .descendants()
        .filter(Node::is_text)
        .filter_map(|n| n.text())
        .collect::<Vec<_>>()
        .join(" ");
    label(&raw, limit)
}

struct Parser<'a> {
    base: &'a Url,
    session: &'a mut Session,
    page: Page,
}
impl Parser<'_> {
    fn token(&mut self, href: &str, kind: Kind) -> String {
        self.session
            .register(self.base, href, kind)
            .unwrap_or_default()
    }
    fn navigation(&mut self, list: Vec<Link>) {
        for link in list {
            match link.rel {
                "next" => self.page.next = self.token(link.href, Kind::Feed),
                "prev" | "previous" => self.page.previous = self.token(link.href, Kind::Feed),
                "search"
                    if link.href.contains('{') || link.mime.contains("opensearchdescription") =>
                {
                    self.page.search = self.token(link.href, Kind::Search)
                }
                _ => (),
            }
        }
    }
    fn add(&mut self, mut item: Item, list: Vec<Link>) -> Result<()> {
        if item.title.is_empty() {
            return Ok(());
        }
        require(self.page.items.len() < 300, "limit")?;
        for l in list {
            let rel = l
                .rel
                .strip_prefix("https://opds-spec.org/")
                .or_else(|| l.rel.strip_prefix("http://opds-spec.org/"))
                .unwrap_or(l.rel);
            match rel {
                "acquisition" | "acquisition/open-access" if item.formats.len() < 12 => {
                    if let Some(fmt) = format(l.mime) {
                        let token = self.token(l.href, Kind::Book(fmt, item.title.clone()));
                        if !token.is_empty() {
                            item.formats.push(Format {
                                format: fmt.into(),
                                token,
                            });
                        }
                    }
                }
                "image/thumbnail" | "http://opds-spec.org/thumbnail" | "thumbnail" => {
                    item.cover = self.token(l.href, Kind::Cover)
                }
                "image" | "cover" if item.cover.is_empty() => {
                    item.cover = self.token(l.href, Kind::Cover)
                }
                "alternate" | "self"
                    if l.mime.contains("opds-publication") || l.mime.contains("type=entry") =>
                {
                    item.detail = self.token(l.href, Kind::Feed)
                }
                "subsection" | "alternate" | "collection"
                    if l.mime.contains("atom+xml") || l.mime.contains("opds+json") =>
                {
                    item.browse = self.token(l.href, Kind::Feed)
                }
                _ => (),
            }
        }
        self.page.items.push(item);
        Ok(())
    }
    fn atom(&mut self, node: Node) -> Result<()> {
        require(
            node.has_tag_name("feed") || node.has_tag_name("entry"),
            "invalid",
        )?;
        self.page.title = xml_text(node, "title", 256);
        self.navigation(xml_links(node));
        for n in node
            .children()
            .chain(std::iter::once(node))
            .filter(|n| n.has_tag_name("entry"))
        {
            let mut item = Item {
                title: xml_text(n, "title", 256),
                summary: xml_text(n, "summary", 4096),
                ..Default::default()
            };
            if item.summary.is_empty() {
                item.summary = xml_text(n, "content", 4096)
            }
            item.author = n
                .children()
                .filter(|n| n.has_tag_name("author"))
                .take(10)
                .map(|a| xml_text(a, "name", 128))
                .collect::<Vec<_>>()
                .join(", ");
            self.add(item, xml_links(n))?;
        }
        Ok(())
    }
    fn json(&mut self, v: &Value) -> Result<()> {
        require(
            v.is_object()
                && ["publications", "groups", "navigation", "links"]
                    .iter()
                    .any(|k| v[*k].is_array()),
            "invalid",
        )?;
        self.page.title = title(&v["metadata"]["title"]);
        self.navigation(links(&v["links"]));
        for group in std::iter::once(v).chain(array(&v["groups"])) {
            for n in array(&group["navigation"]) {
                let browse = self.token(text(&n["href"]), Kind::Feed);
                if !browse.is_empty() {
                    self.add(
                        Item {
                            title: title(&n["title"]),
                            browse,
                            ..Default::default()
                        },
                        vec![],
                    )?;
                }
            }
            let single = !group["publications"].is_array()
                && links(&group["links"])
                    .iter()
                    .any(|l| l.rel.contains("acquisition"));
            for book in array(&group["publications"]).chain(single.then_some(group)) {
                let meta = &book["metadata"];
                let authors = &meta["author"];
                let author = array(authors)
                    .chain((!authors.is_array()).then_some(authors))
                    .take(10)
                    .map(|a| title(a.get("name").unwrap_or(a)))
                    .collect::<Vec<_>>()
                    .join(", ");
                let cover = array(&book["images"])
                    .find_map(|img| {
                        self.session
                            .register(self.base, text(&img["href"]), Kind::Cover)
                    })
                    .unwrap_or_default();
                let mut facts = Vec::new();
                for k in ["publisher", "published", "language", "identifier"] {
                    let val = &meta[k];
                    let value = title(val.get("name").unwrap_or(val));
                    if !value.is_empty() {
                        facts.push(value)
                    }
                }
                let description = label(text(&meta["description"]), 4096);
                if !description.is_empty() {
                    facts.push(description)
                }
                self.add(
                    Item {
                        title: title(&meta["title"]),
                        author,
                        cover,
                        summary: facts.join(" · "),
                        ..Default::default()
                    },
                    links(&book["links"]),
                )?;
            }
        }
        Ok(())
    }
}

fn xml(input: &str) -> Result<Document<'_>> {
    Document::parse_with_options(
        input,
        ParsingOptions {
            nodes_limit: 40000,
            allow_dtd: false,
            ..Default::default()
        },
    )
    .map_err(|_| "invalid")
}
pub(super) fn parse_feed(data: &[u8], base: &Url, session: &mut Session) -> Result<Page> {
    let s = std::str::from_utf8(data)
        .map_err(|_| "invalid")?
        .trim_start_matches('\u{feff}')
        .trim_start();
    let mut parser = Parser {
        base,
        session,
        page: Page::default(),
    };
    if s.starts_with('<') {
        parser.atom(xml(s)?.root_element())?
    } else {
        parser.json(&parse::<Value>(s)?)?
    }
    Ok(parser.page)
}
pub(super) fn search_template(data: &[u8]) -> Result<String> {
    let doc = xml(std::str::from_utf8(data).map_err(|_| "invalid")?)?;
    require(
        doc.root_element().has_tag_name("OpenSearchDescription"),
        "invalid",
    )?;
    doc.descendants()
        .filter(|e| {
            e.has_tag_name("Url")
                && e.attribute("type")
                    .is_some_and(|t| t.contains("atom+xml") || t.contains("opds+json"))
        })
        .filter_map(|e| e.attribute("template"))
        .find(|t| t.contains("{searchTerms}"))
        .map(String::from)
        .ok_or("unsupported")
}
