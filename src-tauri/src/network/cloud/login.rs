//! Native sign-in. The webview receives a short-lived request ID, a visible
//! Microsoft user code where needed and finally a device-sealed grant.
use super::*;
use ring::rand::{SecureRandom, SystemRandom};
use std::collections::HashMap;
#[cfg(windows)]
use std::net::TcpListener;
use std::sync::{LazyLock, Mutex};
use ureq::http::Request;

const MS: &str = "https://login.microsoftonline.com/common/oauth2/v2.0/token";
const DROPBOX: &str = "https://api.dropboxapi.com/oauth2/token";
const GOOGLE: &str = "https://oauth2.googleapis.com/token";

fn token_endpoint(kind: Kind) -> Result<&'static str> {
    match kind {
        Kind::Onedrive => Ok(MS),
        Kind::Googledrive => Ok(GOOGLE),
        Kind::Dropbox => Ok(DROPBOX),
        _ => Err(BAD),
    }
}
fn form(endpoint: &str, fields: &[(&str, &str)]) -> Result<Value> {
    let body = url::form_urlencoded::Serializer::new(String::new())
        .extend_pairs(fields)
        .finish();
    let req = Request::post(endpoint)
        .header("Content-Type", "application/x-www-form-urlencoded")
        .body(body.as_bytes())
        .map_err(|_| BAD)?;
    let mut res = crate::sync::dav::agent(30).run(req).map_err(|_| IO)?;
    if res.status().is_server_error() || res.status() == 429 {
        return Err(IO);
    }
    let mut data = Vec::new();
    res.body_mut()
        .as_reader()
        .take(65537)
        .read_to_end(&mut data)?;
    if data.len() > 65536 {
        return Err(LIMIT);
    }
    serde_json::from_slice(&data).map_err(|_| AUTH)
}

pub(super) fn field<'a>(v: &'a Value, name: &str) -> Result<&'a str> {
    v[name]
        .as_str()
        .filter(|s| !s.is_empty() && s.len() <= 16384 && !s.chars().any(char::is_control))
        .ok_or(AUTH)
}

struct Token {
    value: String,
    expires: Instant,
}
// Reuse one access token across cover reads and parallel workers. Never use a
// display name or a path as the cache key.
static TOKENS: LazyLock<Mutex<HashMap<[u8; 32], Token>>> = LazyLock::new(Default::default);
fn key(grant: &Grant) -> Result<[u8; 32]> {
    Ok(
        Sha256::digest(serde_json::to_vec(&(grant.provider, &grant.access)).map_err(|_| BAD)?)
            .into(),
    )
}
fn token(data: &Value) -> Result<Token> {
    let ttl = data["expires_in"]
        .as_u64()
        .unwrap_or(300)
        .min(14400)
        .saturating_sub(90);
    Ok(Token {
        value: field(data, "access_token")?.into(),
        expires: Instant::now() + Duration::from_secs(ttl),
    })
}
pub(super) fn invalidate(grant: &Grant) -> Result<()> {
    TOKENS.lock().map_err(|_| IO)?.remove(&key(grant)?);
    Ok(())
}
pub(super) fn access(grant: &Grant) -> Result<String> {
    let Access::Account {
        client,
        secret,
        refresh,
        ..
    } = &grant.access
    else {
        return Err(BAD);
    };
    let key = key(grant)?;
    let mut cache = TOKENS.lock().map_err(|_| IO)?;
    cache.retain(|_, t| t.expires > Instant::now());
    if let Some(token) = cache.get(&key) {
        return Ok(token.value.clone());
    }
    let mut fields = vec![
        ("client_id", client.as_str()),
        ("refresh_token", refresh.as_str()),
        ("grant_type", "refresh_token"),
    ];
    if !secret.is_empty() {
        fields.push(("client_secret", secret))
    }
    let data = form(token_endpoint(grant.provider)?, &fields)?;
    let token = token(&data)?;
    let value = token.value.clone();
    cache.insert(key, token);
    Ok(value)
}

#[derive(Default)]
pub(crate) struct Login(Mutex<Option<Pending>>);
struct Pending {
    ticket: String,
    provider: Kind,
    client: String,
    secret: String,
    expires: Instant,
    flow: Flow,
}
enum Flow {
    Microsoft {
        device: String,
        next: Instant,
        interval: Duration,
    },
    Dropbox {
        verifier: String,
    },
    #[cfg(windows)]
    Google {
        verifier: String,
        listener: TcpListener,
        redirect: String,
    },
}
fn pkce() -> Result<(String, String)> {
    let mut bytes = [0; 32];
    SystemRandom::new().fill(&mut bytes).map_err(|_| AUTH)?;
    let verifier = BASE64_URL_SAFE_NO_PAD.encode(bytes);
    let challenge = BASE64_URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
    Ok((verifier, challenge))
}
impl Login {
    pub(crate) fn start(
        &self,
        storage: &dyn Storage,
        provider: Kind,
        client: String,
        secret: String,
    ) -> Result<Value> {
        if client.is_empty()
            || client.len() > 256
            || !client
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-._".contains(&b))
            || secret.len() > 512
            || secret.chars().any(char::is_control)
            || (provider != Kind::Googledrive && !secret.is_empty())
        {
            return Err(BAD);
        }
        let ticket = id();
        let mut user_code = String::new();
        let mut ttl = 600;
        let (verifier, challenge) = pkce()?;
        let (flow, address) = match provider {
            Kind::Onedrive => {
                let device = form(
                    "https://login.microsoftonline.com/common/oauth2/v2.0/devicecode",
                    &[
                        ("client_id", &client),
                        (
                            "scope",
                            "https://graph.microsoft.com/Files.Read offline_access",
                        ),
                    ],
                )?;
                user_code = field(&device, "user_code")?.into();
                let interval =
                    Duration::from_secs(device["interval"].as_u64().unwrap_or(5).clamp(5, 60));
                ttl = device["expires_in"].as_u64().unwrap_or(900).min(900);
                (
                    Flow::Microsoft {
                        device: field(&device, "device_code")?.into(),
                        next: Instant::now() + interval,
                        interval,
                    },
                    "https://microsoft.com/devicelogin".to_owned(),
                )
            }
            Kind::Dropbox => {
                let url = Url::parse_with_params(
                    "https://www.dropbox.com/oauth2/authorize",
                    [
                        ("client_id", client.as_str()),
                        ("response_type", "code"),
                        ("token_access_type", "offline"),
                        ("scope", "files.metadata.read files.content.read"),
                        ("code_challenge_method", "S256"),
                        ("code_challenge", &challenge),
                    ],
                )
                .map_err(|_| BAD)?;
                (Flow::Dropbox { verifier }, url.to_string())
            }
            #[cfg(windows)]
            Kind::Googledrive => {
                if !client.ends_with(".apps.googleusercontent.com") || secret.is_empty() {
                    return Err(BAD);
                }
                let listener = TcpListener::bind(("127.0.0.1", 0))?;
                listener.set_nonblocking(true)?;
                let redirect = format!("http://{}/", listener.local_addr()?);
                let url = Url::parse_with_params(
                    "https://accounts.google.com/o/oauth2/v2/auth",
                    [
                        ("client_id", client.as_str()),
                        ("response_type", "code"),
                        ("access_type", "offline"),
                        ("prompt", "consent"),
                        ("scope", "https://www.googleapis.com/auth/drive.readonly"),
                        ("code_challenge_method", "S256"),
                        ("code_challenge", &challenge),
                        ("redirect_uri", &redirect),
                        ("state", &ticket),
                    ],
                )
                .map_err(|_| BAD)?;
                (
                    Flow::Google {
                        verifier,
                        listener,
                        redirect,
                    },
                    url.to_string(),
                )
            }
            _ => return Err(BAD),
        };
        // Display Microsoft's code before switching to the system browser.
        if provider != Kind::Onedrive {
            storage
                .authorize(&address)
                .map_err(|_| Failure("driveBrowser"))?;
        }
        let result = json!({"ticket":ticket,"userCode":user_code});
        *self.0.lock().map_err(|_| IO)? = Some(Pending {
            ticket,
            provider,
            client,
            secret,
            expires: Instant::now() + Duration::from_secs(ttl),
            flow,
        });
        Ok(result)
    }
    pub(crate) fn cancel(&self, ticket: &str) -> Result<Value> {
        self.0
            .lock()
            .map_err(|_| IO)?
            .take_if(|p| p.ticket == ticket);
        Ok(Value::Null)
    }
    pub(crate) fn finish(&self, storage: &dyn Storage, ticket: &str, code: &str) -> Result<Value> {
        if code.len() > 2048 || code.chars().any(char::is_control) {
            return Err(BAD);
        }
        let mut slot = self.0.lock().map_err(|_| IO)?;
        slot.take_if(|p| p.expires <= Instant::now());
        let p = slot.as_mut().filter(|p| p.ticket == ticket).ok_or(AUTH)?;
        let mut fields = vec![("client_id", p.client.as_str())];
        #[cfg(windows)]
        let google_code;
        match &mut p.flow {
            Flow::Microsoft {
                device,
                next,
                interval,
            } => {
                if code == "launch" {
                    storage
                        .authorize("https://microsoft.com/devicelogin")
                        .map_err(|_| Failure("driveBrowser"))?;
                    return Ok(Value::Null);
                }
                if *next > Instant::now() {
                    return Ok(Value::Null);
                }
                *next = Instant::now() + *interval;
                fields.extend([
                    ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"),
                    ("device_code", device.as_str()),
                ]);
            }
            Flow::Dropbox { verifier } => {
                if code.is_empty() {
                    return Err(AUTH);
                }
                fields.extend([
                    ("grant_type", "authorization_code"),
                    ("code", code),
                    ("code_verifier", verifier.as_str()),
                ]);
            }
            #[cfg(windows)]
            Flow::Google {
                verifier,
                listener,
                redirect,
            } => {
                let Some(code) = callback(listener, ticket)? else {
                    return Ok(Value::Null);
                };
                google_code = code;
                fields.extend([
                    ("grant_type", "authorization_code"),
                    ("code", google_code.as_str()),
                    ("code_verifier", verifier.as_str()),
                    ("client_secret", p.secret.as_str()),
                    ("redirect_uri", redirect.as_str()),
                ]);
            }
        }
        let data = form(token_endpoint(p.provider)?, &fields)?;
        if let Flow::Microsoft { interval, next, .. } = &mut p.flow {
            match data["error"].as_str() {
                Some("authorization_pending") => return Ok(Value::Null),
                Some("slow_down") => {
                    *interval += Duration::from_secs(5);
                    *next = Instant::now() + *interval;
                    return Ok(Value::Null);
                }
                _ => {}
            }
        }
        let p = slot.take().ok_or(AUTH)?;
        drop(slot);
        let token = token(&data)?;
        let account = api::account(p.provider, &token.value, &data)?;
        let grant = Grant {
            anchor: None,
            provider: p.provider,
            access: Access::Account {
                client: p.client,
                secret: p.secret,
                account,
                refresh: field(&data, "refresh_token")?.into(),
            },
        };
        let result = grant.seal(storage)?;
        TOKENS.lock().map_err(|_| IO)?.insert(key(&grant)?, token);
        Ok(result)
    }
}

#[cfg(windows)]
fn callback(listener: &TcpListener, ticket: &str) -> Result<Option<String>> {
    use std::io::{BufRead, BufReader, ErrorKind};
    let (mut stream, _) = match listener.accept() {
        Ok(pair) => pair,
        Err(e) if e.kind() == ErrorKind::WouldBlock => return Ok(None),
        Err(_) => return Err(IO),
    };
    stream.set_nonblocking(false)?;
    stream.set_read_timeout(Some(Duration::from_secs(2)))?;
    let mut line = String::new();
    if BufReader::new((&stream).take(8192))
        .read_line(&mut line)
        .is_err()
    {
        return Ok(None);
    }
    let Some(path) = line
        .strip_prefix("GET /?")
        .and_then(|s| s.split_once(' '))
        .map(|(q, _)| q)
    else {
        return Ok(None);
    };
    let params: HashMap<_, _> = url::form_urlencoded::parse(path.as_bytes()).collect();
    if params.get("state").map(|s| s.as_ref()) != Some(ticket) {
        return Ok(None);
    }
    let _=stream.write_all(b"HTTP/1.1 200 OK\r\nCache-Control: no-store\r\nContent-Type: text/plain\r\nConnection: close\r\n\r\nStrigis Reader");
    params
        .get("code")
        .filter(|c| !c.is_empty())
        .map(|s| Some(s.to_string()))
        .ok_or(AUTH)
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;
    use std::net::TcpStream;
    #[test]
    fn google_loopback_checks_state_and_decodes_code() {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        listener.set_nonblocking(true).unwrap();
        for state in ["wrong", "ticket"] {
            let mut stream = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
            write!(
                stream,
                "GET /?code=example%2Btest&state={state} HTTP/1.1\r\n\r\n"
            )
            .unwrap();
            let code = callback(&listener, "ticket").unwrap();
            assert_eq!(
                code.as_deref(),
                (state == "ticket").then_some("example+test")
            );
        }
    }
}
