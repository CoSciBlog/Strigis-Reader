//! User-initiated updates. No URLs, commands or save paths from the WebView.
use semver::Version;
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    fs::File,
    io::{Read, Seek, Write},
    sync::{
        Mutex,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
};
use tauri::Manager;
use ureq::Agent;
use url::Url;

type Result<T> = std::result::Result<T, &'static str>;
const BASE: &str = "https://api.github.com/repos/CoSciBlog/Strigis-Reader/releases";
const MAX_PACKAGE: u64 = 512 * 1024 * 1024;
const MAX_INDEX: u64 = 4 * 1024 * 1024;

#[derive(Default)]
pub struct Transfer {
    lock: Mutex<Option<(String, Asset)>>,
    cancelled: AtomicBool,
    bytes: AtomicU64,
}

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", deny_unknown_fields)]
pub enum Request {
    Check {
        token: String,
        previews: bool,
    },
    Download {
        token: String,
        previews: bool,
        version: String,
        digest: String,
        #[serde(default)]
        prepare: bool,
    },
    Install {
        digest: String,
    },
    Progress,
    Cancel,
}

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    draft: bool,
    prerelease: bool,
    assets: Vec<Asset>,
}
#[derive(Deserialize)]
struct Asset {
    id: u64,
    name: String,
    size: u64,
    state: String,
    digest: Option<String>,
}
struct Offer {
    version: Version,
    preview: bool,
    package: Option<Asset>,
}
impl Asset {
    fn sha(&self) -> Option<&str> {
        self.digest
            .as_deref()?
            .strip_prefix("sha256:")
            .filter(|s| s.len() == 64 && s.bytes().all(|c| c.is_ascii_hexdigit()))
    }
}

fn package_suffix(app: &tauri::AppHandle) -> Option<&'static str> {
    #[cfg(windows)]
    {
        if !cfg!(target_arch = "x86_64") {
            return None;
        }
        Some(if app.config().app.app_directories_override.is_some() {
            "windows-x64-portable.zip"
        } else {
            "windows-x64-setup.exe"
        })
    }
    #[cfg(target_os = "android")]
    {
        let _ = app;
        if !cfg!(target_arch = "aarch64") {
            return None;
        }
        Some(if cfg!(debug_assertions) {
            "android-arm64-debug.apk"
        } else {
            "android-arm64-signed.apk"
        })
    }
}

fn select(
    releases: Vec<Release>,
    current: &Version,
    previews: bool,
    suffix: Option<&str>,
) -> Result<Option<Offer>> {
    let (version, release) = releases
        .into_iter()
        .filter(|r| !r.draft)
        .filter_map(|r| {
            let tag = r.tag_name.strip_prefix('v').unwrap_or(&r.tag_name);
            if tag.len() > 100 {
                return None;
            }
            let version = Version::parse(tag).ok()?;
            if !version.build.is_empty() || (!previews && (r.prerelease || !version.pre.is_empty()))
            {
                return None;
            }
            Some((version, r))
        })
        .max_by(|a, b| a.0.cmp_precedence(&b.0))
        .ok_or("empty")?;
    if !version.cmp_precedence(current).is_gt() {
        return Ok(None);
    }
    let package = suffix.and_then(|suffix| {
        let expected = format!("Strigis-Reader-{version}-{suffix}");
        release.assets.into_iter().find(|a| {
            a.name == expected
                && a.state == "uploaded"
                && a.id > 0
                && (1..=MAX_PACKAGE).contains(&a.size)
                && a.sha().is_some()
        })
    });
    Ok(Some(Offer {
        preview: release.prerelease || !version.pre.is_empty(),
        version,
        package,
    }))
}

fn request(
    agent: &Agent,
    url: &str,
    token: &str,
    binary: bool,
) -> Result<ureq::http::Response<ureq::Body>> {
    if token.len() > 512
        || !token
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
    {
        return Err("access");
    }
    let mut req = agent
        .get(url)
        .header("User-Agent", "Strigis-Reader")
        .header(
            "Accept",
            if binary {
                "application/octet-stream"
            } else {
                "application/vnd.github+json"
            },
        );
    if !token.is_empty() {
        req = req.header("Authorization", format!("Bearer {token}"))
    }
    let response = req.call().map_err(|_| "network")?;
    match response.status().as_u16() {
        200 => Ok(response),
        302 if binary => Ok(response),
        403 if response
            .headers()
            .get("x-ratelimit-remaining")
            .is_some_and(|h| h == "0") =>
        {
            Err("rate")
        }
        429 => Err("rate"),
        401 | 403 | 404 => Err("access"),
        _ => Err("network"),
    }
}

fn check(
    agent: &Agent,
    base: &str,
    token: &str,
    previews: bool,
    suffix: Option<&str>,
) -> Result<Option<Offer>> {
    let mut reply = request(agent, &format!("{base}?per_page=100"), token, false)?;
    let mut bytes = Vec::new();
    reply
        .body_mut()
        .as_reader()
        .take(MAX_INDEX + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| "network")?;
    if bytes.len() as u64 > MAX_INDEX {
        return Err("invalid");
    }
    let releases = serde_json::from_slice(&bytes).map_err(|_| "invalid")?;
    let current = Version::parse(env!("CARGO_PKG_VERSION")).map_err(|_| "invalid")?;
    select(releases, &current, previews, suffix)
}

fn redirect(location: &str) -> Result<Url> {
    let url = Url::parse(location).map_err(|_| "invalid")?;
    if url.scheme() != "https"
        || url.port().is_some()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.fragment().is_some()
        || !matches!(
            url.host_str(),
            Some(
                "release-assets.githubusercontent.com"
                    | "objects.githubusercontent.com"
                    | "github-releases.githubusercontent.com"
            )
        )
    {
        return Err("invalid");
    }
    Ok(url)
}

fn download(
    agent: &Agent,
    base: &str,
    token: &str,
    asset: &Asset,
    state: &Transfer,
    out: &mut File,
) -> Result<()> {
    let mut reply = request(agent, &format!("{base}/assets/{}", asset.id), token, true)?;
    if reply.status().as_u16() == 302 {
        let url = redirect(
            reply
                .headers()
                .get("location")
                .and_then(|v| v.to_str().ok())
                .ok_or("invalid")?,
        )?;
        // Never forward the API credential to the storage host.
        reply = request(agent, url.as_str(), "", true)?;
        if reply.status().as_u16() != 200 {
            return Err("invalid");
        }
    }
    verify(reply.body_mut().as_reader(), asset, state, out)
}

fn verify(
    mut input: impl Read,
    asset: &Asset,
    state: &Transfer,
    mut out: impl Write,
) -> Result<()> {
    let mut hasher = Sha256::new();
    let mut buffer = vec![0; 64 * 1024];
    let mut total = 0;
    loop {
        if state.cancelled.load(Ordering::Relaxed) {
            return Err("cancelled");
        }
        let n = input.read(&mut buffer).map_err(|_| "network")?;
        if n == 0 {
            break;
        }
        total += n as u64;
        if total > asset.size || total > MAX_PACKAGE {
            return Err("integrity");
        }
        hasher.update(&buffer[..n]);
        out.write_all(&buffer[..n]).map_err(|_| "save")?;
        state.bytes.store(total, Ordering::Relaxed);
    }
    if total != asset.size
        || !hex(&hasher.finalize()).eq_ignore_ascii_case(asset.sha().ok_or("integrity")?)
    {
        return Err("integrity");
    }
    Ok(())
}

fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write;
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        write!(out, "{b:02x}").expect("writing to a string");
    }
    out
}

#[cfg(windows)]
fn save(_: &tauri::AppHandle, asset: &Asset, source: &mut File) -> Result<bool> {
    let ext = asset.name.rsplit_once('.').ok_or("invalid")?.1;
    let Some(path) = rfd::FileDialog::new()
        .set_file_name(&asset.name)
        .add_filter(ext, &[ext])
        .save_file()
    else {
        return Ok(false);
    };
    if !path
        .extension()
        .is_some_and(|s| s.eq_ignore_ascii_case(ext))
        || path.exists()
    {
        return Err("save");
    }
    let mut dest =
        tempfile::NamedTempFile::new_in(path.parent().ok_or("save")?).map_err(|_| "save")?;
    std::io::copy(source, &mut dest).map_err(|_| "save")?;
    dest.as_file().sync_all().map_err(|_| "save")?;
    dest.persist_noclobber(path).map_err(|_| "save")?;
    Ok(true)
}
#[cfg(target_os = "android")]
fn save(app: &tauri::AppHandle, asset: &Asset, source: &mut File) -> Result<bool> {
    let Some(mut dest) =
        crate::storage::create_document(app, &asset.name, "apk").map_err(|_| "save")?
    else {
        return Ok(false);
    };
    std::io::copy(source, &mut dest)
        .and_then(|_| dest.flush())
        .map_err(|_| "save")?;
    Ok(true)
}

const APK: &str = "strigis-update.apk";

fn checked_update<'a>(
    pending: &'a Option<(String, Asset)>,
    digest: &str,
    cache: &std::path::Path,
    state: &Transfer,
) -> Result<&'a str> {
    let (version, asset) = pending.as_ref().ok_or("expired")?;
    if asset.sha() != Some(digest) {
        return Err("expired");
    }
    let source = File::open(cache.join(APK)).map_err(|_| "expired")?;
    verify(source, asset, state, std::io::sink())?;
    Ok(version)
}

#[cfg(target_os = "android")]
fn install(app: &tauri::AppHandle, version: &str) -> Result<Value> {
    let result: String = app
        .state::<crate::storage::Native>()
        .invoke("installUpdate", json!({"version":version}))
        .map_err(|_| "installer")?;
    match result.as_str() {
        "opened" => Ok(Value::Null),
        "denied" => Err("denied"),
        "incompatible" => Err("incompatible"),
        _ => Err("installer"),
    }
}

#[cfg(not(target_os = "android"))]
fn install(_: &tauri::AppHandle, _: &str) -> Result<Value> {
    Err("invalid")
}

fn run(app: tauri::AppHandle, request: Request) -> Result<Value> {
    let state = app.state::<Transfer>();
    let mut pending = state.lock.try_lock().map_err(|_| "busy")?;
    state.bytes.store(0, Ordering::Relaxed);
    state.cancelled.store(false, Ordering::Relaxed);
    let (token, previews, expected) = match request {
        Request::Check { token, previews } => (token, previews, None),
        Request::Download {
            token,
            previews,
            version,
            digest,
            prepare,
        } => (token, previews, Some((version, digest, prepare))),
        Request::Install { digest } => {
            let cache = app.path().app_cache_dir().map_err(|_| "expired")?;
            let version = checked_update(&pending, &digest, &cache, &state)?;
            return install(&app, version);
        }
        _ => return Err("invalid"),
    };
    let repo: Value =
        serde_json::from_str(include_str!("../../package.json")).map_err(|_| "invalid")?;
    if repo["repository"] != "https://github.com/CoSciBlog/Strigis-Reader" {
        return Err("invalid");
    }
    let suffix = package_suffix(&app);
    let offer = check(&crate::sync::dav::agent(20), BASE, &token, previews, suffix)?;
    if let Some((version, digest, prepare)) = expected {
        let offer = offer.ok_or("changed")?;
        let asset = offer.package.ok_or("changed")?;
        if offer.version.to_string() != version || asset.sha() != Some(digest.as_str()) {
            return Err("changed");
        }
        if prepare && suffix != Some("android-arm64-signed.apk") {
            return Err("invalid");
        }
        if state.cancelled.load(Ordering::Relaxed) {
            return Err("cancelled");
        }
        let cache = app.path().app_cache_dir().map_err(|_| "save")?;
        std::fs::create_dir_all(&cache).map_err(|_| "save")?;
        let mut file = tempfile::NamedTempFile::new_in(&cache).map_err(|_| "save")?;
        download(
            &crate::sync::dav::agent(600),
            BASE,
            &token,
            &asset,
            &state,
            file.as_file_mut(),
        )?;
        if state.cancelled.load(Ordering::Relaxed) {
            return Err("cancelled");
        }
        if prepare {
            file.persist(cache.join(APK)).map_err(|_| "save")?;
            *pending = Some((version, asset));
            return Ok(Value::Bool(true));
        }
        file.rewind().map_err(|_| "save")?;
        return save(&app, &asset, file.as_file_mut()).map(Value::Bool);
    }
    Ok(match offer {
        None => Value::Null,
        Some(item) => json!({"version":item.version.to_string(),"preview":item.preview,
            "package":item.package.map(|a|json!({"name":a.name,"size":a.size,"digest":a.sha()}))}),
    })
}

#[tauri::command]
pub async fn updates(app: tauri::AppHandle, request: Request) -> Result<Value> {
    match request {
        Request::Progress => Ok(json!(app.state::<Transfer>().bytes.load(Ordering::Relaxed))),
        Request::Cancel => {
            app.state::<Transfer>()
                .cancelled
                .store(true, Ordering::Relaxed);
            Ok(Value::Null)
        }
        _ => {
            let downloading = matches!(request, Request::Download { .. });
            let installing = matches!(request, Request::Install { .. });
            let result = tauri::async_runtime::spawn_blocking(move || run(app, request))
                .await
                .map_err(|_| "network")?;
            let event = match result.as_ref().err().copied() {
                None | Some("cancelled" | "busy" | "denied") => return result,
                Some("access") => "update.access_denied",
                Some("integrity") => "update.integrity_failed",
                _ if installing => "update.install_failed",
                _ if downloading => "update.download_failed",
                _ => "update.check_failed",
            };
            crate::diagnostics::journal::capture("error", event);
            result
        }
    }
}

#[cfg(test)]
mod tests;
#[cfg(test)]
pub(crate) use tests::exercise_fixture;
