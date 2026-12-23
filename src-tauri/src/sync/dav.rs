use super::{Profile, Result, Secret, check_cancel, envelope::MAX, require};
use base64::prelude::*;
use std::time::Duration;
use ureq::{Agent, http::Request};
use url::Url;

pub struct Object {
    pub data: Vec<u8>,
    pub tag: String,
}
pub trait Provider {
    fn probe(&mut self) -> Result<()>;
    fn fetch(&mut self) -> Result<Option<Object>>;
    fn replace(&mut self, expected: Option<&str>, bytes: &[u8]) -> Result<()>;
    fn status(&self) -> (Option<u16>, u32) {
        (None, 0)
    }
}
pub fn target(p: &Profile) -> Result<(String, String)> {
    let mut url = Url::parse(&p.server).map_err(|_| "url")?;
    require(
        url.scheme() == "https"
            && url.has_host()
            && url.username().is_empty()
            && url.password().is_none()
            && url.query().is_none()
            && url.fragment().is_none()
            && !p.server.contains(['@', '\\'])
            && p.server.len() <= 1024,
        "url",
    )?;
    require(
        p.directory.len() <= 512
            && !p.profile.is_empty()
            && p.profile.len() <= 64
            && p.profile
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_')),
        "url",
    )?;
    {
        let mut path = url.path_segments_mut().map_err(|_| "url")?;
        path.pop_if_empty();
        if p.provider == "nextcloud" {
            path.extend(["remote.php", "webdav"]);
        }
        for part in p.directory.split('/').filter(|v| !v.is_empty()) {
            require(
                !matches!(part, "." | "..")
                    && !part.contains(['\\', '?', '#'])
                    && !part.chars().any(char::is_control),
                "url",
            )?;
            path.push(part);
        }
        path.push("");
    }
    let mode = if p.encrypted { "vault" } else { "plain" };
    Ok((
        url.to_string(),
        format!("{url}strigis-v1-{}-{mode}.json", p.profile),
    ))
}

pub struct WebDav {
    agent: Agent,
    folder: String,
    url: String,
    auth: String,
    code: Option<u16>,
    retries: u32,
}
impl WebDav {
    pub fn new(p: &Profile, s: &Secret) -> Result<Self> {
        let (folder, url) = target(p)?;
        Ok(Self::at(folder, url, p.timeout, &s.user, &s.password))
    }
    fn at(folder: String, url: String, timeout: u32, user: &str, password: &str) -> Self {
        Self {
            agent: agent(timeout),
            folder,
            url,
            auth: format!(
                "Basic {}",
                BASE64_STANDARD.encode(format!("{user}:{password}"))
            ),
            code: None,
            retries: 0,
        }
    }
    pub(super) fn backup(mut self, p: &Profile, encrypted: bool) -> Self {
        let mode = if encrypted { "vault" } else { "plain" };
        self.url = format!("{}strigis-backup-v1-{}-{mode}.json", self.folder, p.profile);
        self
    }
    pub(super) fn folder_backup(config: &crate::network::Config, encrypted: bool) -> Result<Self> {
        require(
            !config.user.is_empty() && !config.password.is_empty(),
            "credentials",
        )?;
        let folder = config.dav_folder().map_err(|_| "config")?.to_string();
        let mode = if encrypted { "vault" } else { "plain" };
        let url = format!("{folder}strigis-folder-backup-v1-{mode}.json");
        Ok(Self::at(folder, url, 60, &config.user, &config.password))
    }
    fn request(&mut self, method: &str, tag: Option<&str>, bytes: &[u8]) -> Result<Option<Object>> {
        crate::diagnostics::journal::capture("trace", "network.started");
        for attempt in 0..3 {
            check_cancel()?;
            if attempt > 0 {
                self.retries += 1;
                for _ in 0..(5 << attempt) {
                    std::thread::sleep(Duration::from_millis(50));
                    check_cancel()?;
                }
            }
            self.code = None;
            let response = self.once(method, tag, bytes);
            if !matches!(response, Err("network" | "timeout" | "temporary")) || attempt == 2 {
                return response;
            }
        }
        Err("network")
    }
    fn once(&mut self, method: &str, tag: Option<&str>, bytes: &[u8]) -> Result<Option<Object>> {
        let probe = method == "PROPFIND";
        let mut req = Request::builder()
            .method(method)
            .uri(if probe { &self.folder } else { &self.url })
            .header("Authorization", &self.auth)
            .header("Cache-Control", "no-cache");
        if probe {
            req = req.header("Depth", "0");
        }
        if method == "PUT" {
            req = req.header("Content-Type", "application/json");
            req = if let Some(tag) = tag {
                req.header("If-Match", tag)
            } else {
                req.header("If-None-Match", "*")
            };
        }
        let mut res = self
            .agent
            .run(req.body(bytes).map_err(|_| "url")?)
            .map_err(|e| match e {
                ureq::Error::Rustls(_) | ureq::Error::Tls(_) => "certificate",
                ureq::Error::Io(err) if err.get_ref().is_some_and(|e| e.is::<rustls::Error>()) => {
                    "certificate"
                }
                ureq::Error::Timeout(_) => "timeout",
                _ => "network",
            })?;
        let code = res.status().as_u16();
        self.code = Some(code);
        check_cancel()?;
        match code {
            401 | 403 => Err("auth"),
            408 | 429 | 500 | 502 | 503 | 504 => Err("temporary"),
            409 | 412 => Err("changed"),
            404 if method == "GET" => Ok(None),
            404 => Err("folder"),
            200 | 207 if probe => Ok(None),
            200 | 201 | 204 if method == "PUT" => Ok(None),
            200 if method == "GET" => {
                let tag = res
                    .headers()
                    .get("etag")
                    .and_then(|v| v.to_str().ok())
                    .ok_or("etag")?
                    .to_owned();
                require(
                    tag.starts_with('"')
                        && tag.ends_with('"')
                        && tag.len() <= 512
                        && tag.len() >= 2
                        && !tag[1..tag.len() - 1].contains('"'),
                    "etag",
                )?;
                let mut data = Vec::new();
                use std::io::Read;
                let mut reader = res.body_mut().as_reader();
                let mut chunk = [0; 32768];
                loop {
                    check_cancel()?;
                    let n = reader.read(&mut chunk).map_err(|_| "network")?;
                    if n == 0 {
                        break;
                    }
                    require(data.len() + n <= MAX, "limit")?;
                    data.extend_from_slice(&chunk[..n]);
                }
                Ok(Some(Object { data, tag }))
            }
            _ => Err("http"),
        }
    }
}
impl Provider for WebDav {
    fn probe(&mut self) -> Result<()> {
        self.request("PROPFIND", None, &[]).map(|_| ())
    }
    fn fetch(&mut self) -> Result<Option<Object>> {
        self.request("GET", None, &[])
    }
    fn replace(&mut self, expected: Option<&str>, bytes: &[u8]) -> Result<()> {
        match self.request("PUT", expected, bytes) {
            Ok(_) | Err("changed") => {
                let object = self.fetch()?.ok_or("changed")?;
                require(object.data == bytes, "changed")
            }
            Err(e) => Err(e),
        }
    }
    fn status(&self) -> (Option<u16>, u32) {
        (self.code, self.retries)
    }
}

pub(crate) fn agent(timeout: u32) -> Agent {
    // The shared Android and Windows provider supports classical TLS only.
    #[expect(
        deprecated,
        reason = "ring is the selected provider for the Android NDK and MSVC targets"
    )]
    let _ = rustls::crypto::ring::default_provider().install_default();
    let config = Agent::config_builder()
        .https_only(true)
        .allow_non_standard_methods(true)
        .max_redirects(0)
        .proxy(None)
        .http_status_as_error(false)
        .timeout_global(Some(Duration::from_secs(timeout as u64)))
        .build();
    Agent::new_with_config(config)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        io::{BufRead, BufReader, Write},
        process::{Command, Stdio},
    };
    use ureq::tls::{Certificate, RootCerts, TlsConfig};

    #[test]
    fn backup_uses_browsed_path_and_separate_modes() {
        use crate::network::{Config, Kind};
        let mut config = Config {
            provider: Kind::Nextcloud,
            server: "https://example.org/base".into(),
            path: "Shelf/A B".into(),
            user: "reader".into(),
            password: "fixture".into(),
            allow_plain_ftp: false,
        };
        let dav = WebDav::folder_backup(&config, true).unwrap();
        assert_eq!(
            dav.url,
            "https://example.org/base/remote.php/dav/files/reader/Shelf/A%20B/strigis-folder-backup-v1-vault.json"
        );
        config.provider = Kind::Webdav;
        let plain = WebDav::folder_backup(&config, false).unwrap();
        assert_eq!(
            plain.url,
            "https://example.org/base/Shelf/A%20B/strigis-folder-backup-v1-plain.json"
        );
        config.path = "../other".into();
        assert!(WebDav::folder_backup(&config, false).is_err());
        config.path.clear();
        config.provider = Kind::Ftp;
        assert!(WebDav::folder_backup(&config, false).is_err());
    }
    // Test trust is private to this Agent. Production never takes trust material from settings.
    #[test]
    #[ignore = "requires Python 3 and OpenSSL, run via cargo test loopback_https -- --ignored"]
    fn loopback_https() {
        let mut server = Command::new("python")
            .args(["-u", "../scripts/webdav-fixture.py"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let secret = super::super::tests::secret();
        writeln!(
            server.stdin.as_mut().unwrap(),
            "{}:{}",
            secret.user,
            secret.password
        )
        .unwrap();
        let line = BufReader::new(server.stdout.take().unwrap())
            .lines()
            .next()
            .unwrap()
            .unwrap();
        let (port, cert) = line.split_once(' ').unwrap();
        let mut p = super::super::tests::profile();
        p.server = format!("https://127.0.0.1:{port}/");
        let mut dav = WebDav::new(&p, &secret).unwrap();
        assert_eq!(dav.probe(), Err("certificate"));
        let root = Certificate::from_pem(&BASE64_STANDARD.decode(cert).unwrap()).unwrap();
        let tls = TlsConfig::builder()
            .root_certs(RootCerts::new_with_certs(&[root]))
            .build();
        dav.agent = Agent::new_with_config(
            Agent::config_builder()
                .tls_config(tls)
                .https_only(true)
                .allow_non_standard_methods(true)
                .max_redirects(0)
                .timeout_global(Some(Duration::from_secs(5)))
                .http_status_as_error(false)
                .proxy(None)
                .build(),
        );
        let valid = dav.auth.clone();
        dav.auth.clear();
        assert_eq!(dav.probe(), Err("auth"));
        dav.auth = valid;
        dav.probe().unwrap();
        assert!(dav.fetch().unwrap().is_none());
        dav.replace(None, b"one").unwrap();
        assert_eq!(dav.retries, 2);
        let received = dav.fetch().unwrap().unwrap();
        assert_eq!(received.data, b"one");
        dav.replace(Some(&received.tag), b"two").unwrap();
        assert_eq!(dav.replace(Some(&received.tag), b"three"), Err("changed"));
        assert_eq!(dav.fetch().unwrap().unwrap().data, b"two");
        super::super::opds::exercise_fixture(dav.agent.clone(), &p.server, &secret).unwrap();
        crate::network::exercise_dav(dav.agent.clone(), &p.server, &secret.user, &secret.password);
        crate::updates::exercise_fixture(&dav.agent, &p.server, &dav.auth);
        let mut folder = WebDav::folder_backup(
            &crate::network::Config {
                provider: crate::network::Kind::Nextcloud,
                server: p.server.clone(),
                path: "Selected folder".into(),
                user: secret.user.clone(),
                password: secret.password.clone(),
                allow_plain_ftp: false,
            },
            false,
        )
        .unwrap();
        folder.agent = dav.agent.clone();
        assert!(folder.fetch().unwrap().is_none());
        folder.replace(None, b"folder copy").unwrap();
        assert_eq!(folder.fetch().unwrap().unwrap().data, b"folder copy");
        let mut backup = dav.backup(&p, true);
        assert!(backup.fetch().unwrap().is_none());
        backup.replace(None, b"example envelope").unwrap();
        assert_eq!(backup.fetch().unwrap().unwrap().data, b"example envelope");
        drop(server.stdin.take());
        assert!(server.wait().unwrap().success());
    }
}
