use super::*;
use std::net::{SocketAddr, TcpStream};
use suppaftp::{FtpError, FtpStream, Mode, Status, types::FileType};

pub(super) struct Ftp {
    client: FtpStream,
    root: String,
}

fn socket(address: SocketAddr) -> std::io::Result<TcpStream> {
    let s = TcpStream::connect_timeout(&address, Duration::from_secs(8))?;
    s.set_read_timeout(Some(Duration::from_secs(20)))?;
    s.set_write_timeout(Some(Duration::from_secs(20)))?;
    Ok(s)
}

impl Ftp {
    pub(super) fn new(config: &Config) -> Result<Self> {
        let url = config.url("ftp")?;
        if url.path() != "/" || !config.allow_plain_ftp {
            return Err(BAD);
        }
        let stream = url
            .socket_addrs(|| Some(21))
            .map_err(|_| IO)?
            .into_iter()
            .take(4)
            .find_map(|addr| socket(addr).ok())
            .ok_or(IO)?;
        let peer = stream.peer_addr().map_err(|_| IO)?.ip();
        let mut client = FtpStream::connect_with_stream(stream)
            .map_err(|_| IO)?
            .passive_stream_builder(move |addr| {
                // Never dial a different host or a privileged port from a PASV reply.
                if addr.port() < 1024 {
                    return Err(FtpError::BadResponse);
                }
                socket(SocketAddr::new(peer, addr.port())).map_err(FtpError::ConnectionError)
            });
        client.set_passive_nat_workaround(true);
        if peer.is_ipv6() {
            client.set_mode(Mode::ExtendedPassive)
        }
        let (user, password) = if config.user.is_empty() {
            ("anonymous", "anonymous@")
        } else {
            (config.user.as_str(), config.password.as_str())
        };
        client.login(user, password).map_err(|_| AUTH)?;
        client.transfer_type(FileType::Binary).map_err(|_| IO)?;
        Ok(Self {
            client,
            root: format!("/{}", config.path.trim_matches('/')),
        })
    }
}

impl Folder for Ftp {
    fn root(&self) -> String {
        self.root.clone()
    }
    fn list(&mut self, location: &str) -> Result<Vec<Entry>> {
        let (_, mut stream) = self
            .client
            .custom_data_command(
                format!("MLSD {location}"),
                &[Status::AlreadyOpen, Status::AboutToSend],
            )
            .map_err(|_| Failure("networkMlsd"))?;
        let data = listing(&mut stream)?;
        stream.finish().map_err(|_| IO)?;
        parse(location, &data)
    }
    fn range(&mut self, item: &Entry, offset: u64, buf: &mut [u8]) -> Result<()> {
        if offset != 0 {
            self.client
                .resume_transfer(usize::try_from(offset).map_err(|_| LIMIT)?)
                .map_err(|_| IO)?;
        }
        let mut stream = self.client.retr_as_stream(&item.locator).map_err(|_| IO)?;
        stream.read_exact(buf)?;
        if offset + buf.len() as u64 == item.size as u64 {
            stream.finish().map_err(|_| IO)?;
        } else {
            self.client.abort(stream).map_err(|_| IO)?;
        }
        Ok(())
    }
    fn fetch(&mut self, location: &str, transfer: &mut Transfer<'_>) -> Result<()> {
        let mut stream = self.client.retr_as_stream(location).map_err(|_| IO)?;
        transfer.receive(&mut stream)?;
        stream.finish().map_err(|_| IO)?;
        Ok(())
    }
}

fn parse(folder: &str, data: &str) -> Result<Vec<Entry>> {
    let mut entries = Vec::new();
    for line in data.lines().filter(|s| !s.trim().is_empty()) {
        let (facts, name) = line.trim_start().split_once(' ').ok_or(LIST)?;
        let mut kind = String::new();
        let mut size = -1;
        let mut modified = 0;
        for fact in facts.split(';').filter(|v| !v.is_empty()) {
            let (key, value) = fact.split_once('=').ok_or(LIST)?;
            match key.to_ascii_lowercase().as_str() {
                "type" => kind = value.to_ascii_lowercase(),
                "size" => size = value.parse::<i64>().ok().filter(|s| *s >= 0).ok_or(LIST)?,
                "modify" => modified = stamp(value),
                _ => {}
            }
        }
        let directory = match kind.as_str() {
            "file" => false,
            "dir" => true,
            "" => return Err(LIST),
            _ => continue,
        };
        component(name)?;
        if entries.len() >= PAGE_LIMIT {
            return Err(LIMIT);
        }
        entries.push(Entry {
            locator: format!("{}/{name}", folder.trim_end_matches('/')),
            name: name.into(),
            directory,
            size,
            stamp: modified,
        });
    }
    Ok(entries)
}

#[test]
fn reject_ambiguous_mlsd_rows() {
    for line in [
        "type=dir; ..",
        "type=file; sub/book",
        "type=file;size=-1; x",
        "size=1; x",
        "type=file; a\rb",
    ] {
        assert!(parse("/", line).is_err());
    }
    assert!(
        parse("/", "type=cdir; .\r\ntype=pdir; ..")
            .unwrap()
            .is_empty()
    );
}
