//! Microsoft Graph, Google Drive v3 and Dropbox v2. No arbitrary server or
//! provider URL is accepted from a library action.
use super::*;
use std::collections::HashSet;
use ureq::{
    Agent, Body,
    http::{Request, Response},
};
const GRAPH: &str = "https://graph.microsoft.com/v1.0/me/drive";
const GOOGLE: &str = "https://www.googleapis.com/drive/v3";
const DROPBOX: &str = "https://api.dropboxapi.com/2/files/list_folder";

pub(super) struct Drive {
    grant: Grant,
    http: Agent,
}
fn run(http: &Agent, req: Request<Vec<u8>>) -> Result<Response<Body>> {
    let res = http.run(req).map_err(|_| IO)?;
    match res.status().as_u16() {
        200 | 206 | 302 => Ok(res),
        401 | 403 => Err(AUTH),
        404 | 409 => Err(LIST),
        _ => Err(IO),
    }
}
fn json_body(mut response: Response<Body>, remaining: &mut u64) -> Result<Value> {
    if response.status() != 200 {
        return Err(IO);
    }
    let mut bytes = Vec::new();
    response
        .body_mut()
        .as_reader()
        .take(*remaining + 1)
        .read_to_end(&mut bytes)?;
    *remaining = remaining.checked_sub(bytes.len() as u64).ok_or(LIMIT)?;
    serde_json::from_slice(&bytes).map_err(|_| LIST)
}
pub(super) fn account(kind: Kind, token: &str, data: &Value) -> Result<String> {
    let url = match kind {
        Kind::Dropbox => return Ok(login::field(data, "account_id")?.to_owned()),
        Kind::Onedrive => format!("{GRAPH}?$select=id"),
        Kind::Googledrive => format!("{GOOGLE}/about?fields=user(permissionId)"),
        _ => return Err(BAD),
    };
    let req = Request::get(url)
        .header("Authorization", format!("Bearer {token}"))
        .body(Vec::new())
        .map_err(|_| BAD)?;
    let v = json_body(run(&crate::sync::dav::agent(30), req)?, &mut 65536)?;
    if kind == Kind::Onedrive {
        login::field(&v, "id")
    } else {
        login::field(&v["user"], "permissionId")
    }
    .map(str::to_owned)
}

fn graph_page(url: &str) -> Result<String> {
    let u = Url::parse(url).map_err(|_| LIST)?;
    if u.scheme() != "https"
        || u.host_str() != Some("graph.microsoft.com")
        || u.port().is_some()
        || !u.username().is_empty()
        || u.password().is_some()
        || u.fragment().is_some()
        || !u.path().starts_with("/v1.0/")
        || !u.path().ends_with("/children")
    {
        return Err(LIST);
    }
    Ok(u.to_string())
}
fn download_redirect(raw: &str) -> Result<Url> {
    let u = Url::parse(raw).map_err(|_| LIST)?;
    let host = u.host_str().ok_or(LIST)?;
    if u.scheme() != "https"
        || u.port().is_some()
        || !u.username().is_empty()
        || u.password().is_some()
        || ![
            ".sharepoint.com",
            ".1drv.com",
            ".storage.live.com",
            ".onedrive.com",
            ".sharepoint-df.com",
        ]
        .iter()
        .any(|tail| host.ends_with(tail))
    {
        return Err(LIST);
    }
    Ok(u)
}
fn locator(kind: Kind, id: &str) -> Result<&str> {
    if id.is_empty()
        || id.len() > 512
        || matches!(id, "." | "..")
        || !id
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"-_.!:".contains(&c))
        || (kind == Kind::Dropbox && !id.starts_with("id:"))
    {
        return Err(LIST);
    }
    Ok(id)
}

fn page(kind: Kind, root: &str, cursor: &str) -> Result<Request<Vec<u8>>> {
    if root != "root" {
        locator(kind, root)?;
    }
    let req = match kind {
        Kind::Onedrive => {
            let url = if cursor.is_empty() {
                let item = if root == "root" {
                    "root".into()
                } else {
                    format!("items/{root}")
                };
                format!(
                    "{GRAPH}/{item}/children?$select=id,name,file,folder,size,eTag,remoteItem&$top=200"
                )
            } else {
                graph_page(cursor)?
            };
            Request::get(url).body(Vec::new())
        }
        Kind::Googledrive => {
            let mut url = Url::parse(&format!("{GOOGLE}/files")).map_err(|_| BAD)?;
            url.query_pairs_mut().append_pair("q",&format!("'{root}' in parents and trashed = false"))
                .append_pair("pageSize","1000")
                .append_pair("fields","nextPageToken,incompleteSearch,files(id,name,mimeType,size,version,modifiedTime)");
            if !cursor.is_empty() {
                url.query_pairs_mut().append_pair("pageToken", cursor);
            }
            Request::get(url.as_str()).body(Vec::new())
        }
        Kind::Dropbox => {
            let (endpoint, data) = if cursor.is_empty() {
                (
                    DROPBOX.to_owned(),
                    json!({"path":if root=="root"{""}else{root},"limit":1000}),
                )
            } else {
                (format!("{DROPBOX}/continue"), json!({"cursor":cursor}))
            };
            Request::post(endpoint)
                .header("Content-Type", "application/json")
                .body(data.to_string().into_bytes())
        }
        _ => return Err(BAD),
    };
    req.map_err(|_| BAD)
}

fn parse(kind: Kind, data: &Value, items: &mut Vec<Entry>) -> Result<String> {
    let (rows, next) = match kind {
        Kind::Onedrive => (&data["value"], &data["@odata.nextLink"]),
        Kind::Googledrive => {
            if data["incompleteSearch"] == true {
                return Err(LIST);
            }
            (&data["files"], &data["nextPageToken"])
        }
        Kind::Dropbox => (
            &data["entries"],
            if data["has_more"].as_bool().ok_or(LIST)? {
                login::field(data, "cursor")?;
                &data["cursor"]
            } else {
                &Value::Null
            },
        ),
        _ => return Err(BAD),
    };
    for v in rows.as_array().ok_or(LIST)? {
        let (directory, revision) = match kind {
            Kind::Onedrive => {
                if !v["remoteItem"].is_null() || (v["file"].is_null() && v["folder"].is_null()) {
                    continue;
                }
                (!v["folder"].is_null(), &v["eTag"])
            }
            Kind::Googledrive => {
                let mime = v["mimeType"].as_str().ok_or(LIST)?;
                let dir = mime == "application/vnd.google-apps.folder";
                if !dir && mime.starts_with("application/vnd.google-apps.") {
                    continue;
                }
                (dir, &v["version"])
            }
            Kind::Dropbox => match v[".tag"].as_str() {
                Some("folder") => (true, &Value::Null),
                Some("file") => (false, &v["rev"]),
                _ => continue,
            },
            _ => return Err(BAD),
        };
        let name = v["name"].as_str().ok_or(LIST)?;
        if component(name).is_err() {
            continue;
        }
        let id = locator(kind, v["id"].as_str().ok_or(LIST)?)?;
        let size = v["size"]
            .as_i64()
            .or_else(|| v["size"].as_str()?.parse().ok())
            .unwrap_or(-1);
        let rev = revision
            .as_str()
            .or_else(|| v["modifiedTime"].as_str())
            .unwrap_or("");
        items.push(Entry {
            locator: id.into(),
            name: name.into(),
            directory,
            size,
            stamp: stamp(&format!("{id}/{rev}")),
        });
        if items.len() > PAGE_LIMIT {
            return Err(LIMIT);
        }
    }
    if next.is_null() {
        return Ok(String::new());
    }
    let cursor = next
        .as_str()
        .filter(|v| !v.is_empty() && v.len() <= 16384)
        .ok_or(LIST)?;
    Ok(cursor.into())
}

fn media(kind: Kind, id: &str) -> Result<Request<Vec<u8>>> {
    let id = locator(kind, id)?;
    let req = match kind {
        Kind::Onedrive => Request::get(format!("{GRAPH}/items/{id}/content")),
        Kind::Googledrive => Request::get(format!("{GOOGLE}/files/{id}?alt=media")),
        Kind::Dropbox => Request::post("https://content.dropboxapi.com/2/files/download")
            .header("Dropbox-API-Arg", json!({"path":id}).to_string()),
        _ => return Err(BAD),
    };
    req.body(Vec::new()).map_err(|_| BAD)
}
impl Drive {
    pub(super) fn new(grant: Grant) -> Result<Self> {
        if !matches!(grant.access, Access::Account { .. }) {
            return Err(BAD);
        }
        Ok(Self {
            grant,
            http: crate::sync::dav::agent(120),
        })
    }
    fn send(&self, mut req: Request<Vec<u8>>) -> Result<Response<Body>> {
        let token = login::access(&self.grant)?;
        req.headers_mut().insert(
            "Authorization",
            format!("Bearer {token}").parse().map_err(|_| AUTH)?,
        );
        match run(&self.http, req) {
            Err(Failure("networkAuth")) => {
                login::invalidate(&self.grant)?;
                Err(AUTH)
            }
            other => other,
        }
    }
    fn download(&self, id: &str, range: Option<String>) -> Result<Response<Body>> {
        let kind = self.grant.provider;
        let mut req = media(kind, id)?;
        if let Some(value) = &range {
            req.headers_mut()
                .insert("Range", value.parse().map_err(|_| BAD)?);
        }
        let mut res = self.send(req)?;
        // Graph returns a pre-authorized URL. Never forward the bearer token.
        if kind == Kind::Onedrive && res.status() == 302 {
            let url = download_redirect(
                res.headers()
                    .get("location")
                    .and_then(|v| v.to_str().ok())
                    .ok_or(LIST)?,
            )?;
            let mut next = Request::get(url.as_str());
            if let Some(value) = &range {
                next = next.header("Range", value)
            }
            res = run(&self.http, next.body(Vec::new()).map_err(|_| BAD)?)?;
        }
        if res.status().as_u16() != if range.is_some() { 206 } else { 200 } {
            return Err(IO);
        }
        Ok(res)
    }
}

// Drive permits siblings with identical names. Preserve extensions when
// assigning distinct path components to the otherwise ambiguous entries.
fn disambiguate(items: &mut [Entry]) -> Result<()> {
    let mut counts = std::collections::HashMap::new();
    for item in items.iter() {
        *counts.entry(item.name.clone()).or_insert(0usize) += 1;
    }
    for item in items {
        if counts[&item.name] < 2 {
            continue;
        }
        let (stem, ext) = if !item.directory
            && let Some(i) = item.name.rfind('.')
        {
            item.name.split_at(i)
        } else {
            (item.name.as_str(), "")
        };
        let suffix = stamp(&item.locator) as u32;
        item.name = format!("{stem} [{suffix:08x}]{ext}");
        component(&item.name)?;
    }
    Ok(())
}

impl Folder for Drive {
    fn root(&self) -> String {
        "root".into()
    }
    fn list(&mut self, location: &str) -> Result<Vec<Entry>> {
        let kind = self.grant.provider;
        let mut items = Vec::new();
        let mut cursor = String::new();
        let mut seen = HashSet::new();
        let mut remaining = LIST_BYTES;
        loop {
            let req = page(kind, location, &cursor)?;
            cursor = parse(
                kind,
                &json_body(self.send(req)?, &mut remaining)?,
                &mut items,
            )?;
            if cursor.is_empty() {
                break;
            }
            if !seen.insert(cursor.clone()) || seen.len() > 1000 {
                return Err(LIMIT);
            }
        }
        if kind == Kind::Googledrive {
            disambiguate(&mut items)?;
        }
        let mut names = HashSet::new();
        if items.iter().any(|e| !names.insert(&e.name)) {
            return Err(Failure("driveDuplicate"));
        }
        Ok(items)
    }
    fn fetch(&mut self, location: &str, t: &mut Transfer<'_>) -> Result<()> {
        t.receive(self.download(location, None)?.body_mut().as_reader())
    }
    fn range(&mut self, item: &Entry, offset: u64, buf: &mut [u8]) -> Result<()> {
        if buf.is_empty() {
            return Ok(());
        }
        let end = offset.checked_add(buf.len() as u64 - 1).ok_or(LIMIT)?;
        let mut res = self.download(&item.locator, Some(format!("bytes={offset}-{end}")))?;
        let expected = format!("bytes {offset}-{end}/{}", item.size);
        if res
            .headers()
            .get("Content-Range")
            .and_then(|v| v.to_str().ok())
            != Some(expected.as_str())
        {
            return Err(IO);
        }
        res.body_mut().as_reader().read_exact(buf)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cloud_pages_and_media_stay_on_the_provider() {
        let mut items = Vec::new();
        let link = "https://graph.microsoft.com/v1.0/me/drive/root/children?$skiptoken=next";
        let next=parse(Kind::Onedrive,&json!({"value":[{"id":"a!1","name":"Folder","folder":{}},{"id":"a!2","name":"Novel.epub","file":{},"size":34,"eTag":"one"}],"@odata.nextLink":link}),&mut items).unwrap();
        assert_eq!(page(Kind::Onedrive, "root", &next).unwrap().uri(), link);
        assert!(items[0].directory);
        assert_eq!(items[1].size, 34);
        assert_eq!(
            media(Kind::Onedrive, "a!2").unwrap().uri().path(),
            "/v1.0/me/drive/items/a!2/content"
        );
        items.clear();
        let next=parse(Kind::Googledrive,&json!({"files":[{"id":"abc","name":"Folder","mimeType":"application/vnd.google-apps.folder"},{"id":"x-1","name":"書.pdf","mimeType":"application/pdf","size":"42","version":"2"},{"name":"Skip","mimeType":"application/vnd.google-apps.document"}],"nextPageToken":"a&b"}),&mut items).unwrap();
        let url = page(Kind::Googledrive, "abc", &next)
            .unwrap()
            .uri()
            .to_string();
        assert!(url.contains("pageToken=a%26b") && url.contains("abc"));
        assert_eq!(items.len(), 2);
        assert_eq!(items[1].size, 42);
        let mut second = items[1].clone();
        second.locator = "other".into();
        items.push(second);
        disambiguate(&mut items).unwrap();
        assert_ne!(items[1].name, items[2].name);
        assert!(items[1].name.ends_with(".pdf"));
        assert_eq!(
            media(Kind::Googledrive, "x-1").unwrap().uri().query(),
            Some("alt=media")
        );
        items.clear();
        let next=parse(Kind::Dropbox,&json!({"entries":[{".tag":"folder","name":"Shelf","id":"id:abc"},{".tag":"file","name":"File.txt","id":"id:def","size":12,"rev":"a"}],"has_more":true,"cursor":"cursor"}),&mut items).unwrap();
        assert!(items[0].directory);
        assert_eq!(items[1].size, 12);
        assert_eq!(
            page(Kind::Dropbox, "root", &next).unwrap().uri().path(),
            "/2/files/list_folder/continue"
        );
        let req = media(Kind::Dropbox, "id:def").unwrap();
        assert_eq!(req.headers()["Dropbox-API-Arg"], r#"{"path":"id:def"}"#);
        assert_eq!(req.uri().host(), Some("content.dropboxapi.com"));
    }
    #[test]
    fn cloud_rejects_foreign_cursors_redirects_and_invalid_ids() {
        for url in [
            "https://graph.microsoft.com.example.com/v1.0/children",
            "http://graph.microsoft.com/v1.0/children",
            "https://user@graph.microsoft.com/v1.0/children",
            "https://graph.microsoft.com/beta/children",
        ] {
            assert!(graph_page(url).is_err());
        }
        assert!(download_redirect("https://tenant.sharepoint.com/path?token=x").is_ok());
        assert!(download_redirect("https://tenant.sharepoint.com.example.org/file").is_err());
        assert!(download_redirect("http://127.0.0.1/").is_err());
        for kind in [Kind::Onedrive, Kind::Googledrive, Kind::Dropbox] {
            assert!(page(kind, "../secret", "").is_err());
            assert!(media(kind, "id:one?file=bad").is_err());
        }
        assert!(
            parse(
                Kind::Googledrive,
                &json!({"incompleteSearch":true,"files":[]}),
                &mut vec![]
            )
            .is_err()
        );
        assert!(
            parse(
                Kind::Dropbox,
                &json!({"has_more":true,"entries":[]}),
                &mut vec![]
            )
            .is_err()
        );
    }
}
