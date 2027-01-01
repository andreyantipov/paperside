//! The small part of HTTP/1.1 that a browser needs: one request after another on a connection.

use std::io;
use std::net::{Ipv4Addr, SocketAddr};
use std::time::{Duration, Instant};

use crate::{Host, Session};

const MAX_HEAD: usize = 8 * 1024;
const STALL: Duration = Duration::from_secs(10);
const STEP: Duration = Duration::from_millis(250);
/// A little less than the server waits, so that it does not leave when the next request is on its way.
const KEEP: &str = "Connection: keep-alive\r\nKeep-Alive: timeout=8";

pub struct Request {
    pub method: String,
    pub path: String,
    query: Vec<(String, String)>,
    pub host: String,
    pub origin: Option<String>,
    pub if_none_match: Option<String>,
    pub length: Option<u64>,
    pub chunked: bool,
    /// The client wants to ask more on this connection.
    keep: bool,
}

impl Request {
    pub fn query(&self, name: &str) -> Option<&str> {
        self.query.iter().find(|(key, _)| key == name).map(|(_, value)| value.as_str())
    }

    fn parse(head: &str) -> Option<Self> {
        let mut lines = head.split("\r\n");
        let mut first = lines.next()?.split(' ');
        let (method, target, version) = (first.next()?, first.next()?, first.next()?);
        if first.next().is_some() || !version.starts_with("HTTP/1.") || !target.starts_with('/') {
            return None;
        }
        let (path, query) = target.split_once('?').unwrap_or((target, ""));
        let mut request = Self {
            method: method.into(),
            path: path.into(),
            query: Vec::new(),
            host: String::new(),
            origin: None,
            if_none_match: None,
            length: None,
            chunked: false,
            keep: version == "HTTP/1.1",
        };
        for pair in query.split('&').filter(|pair| !pair.is_empty()) {
            let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
            request.query.push((decode(key)?, decode(value)?));
        }
        for line in lines.filter(|line| !line.is_empty()) {
            let (name, value) = line.split_once(':')?;
            let value = value.trim();
            match name.to_ascii_lowercase().as_str() {
                "host" => request.host = value.to_ascii_lowercase(),
                "origin" => request.origin = Some(value.to_ascii_lowercase()),
                "if-none-match" => request.if_none_match = Some(value.into()),
                "content-length" => {
                    let length = value.parse().ok()?;
                    if request.length.is_some_and(|old| old != length) {
                        return None;
                    }
                    request.length = Some(length);
                }
                "transfer-encoding" => request.chunked = true,
                "connection" if value.eq_ignore_ascii_case("close") => request.keep = false,
                _ => {}
            }
        }
        Some(request)
    }
}

/// Decodes a query part. Bytes that are not UTF-8 are refused.
fn decode(text: &str) -> Option<String> {
    let mut out = Vec::with_capacity(text.len());
    let mut bytes = text.bytes();
    while let Some(byte) = bytes.next() {
        out.push(match byte {
            b'+' => b' ',
            b'%' => {
                let high = char::from(bytes.next()?).to_digit(16)?;
                let low = char::from(bytes.next()?).to_digit(16)?;
                (high * 16 + low) as u8
            }
            other => other,
        });
    }
    String::from_utf8(out).ok()
}

pub struct Connection {
    session: Box<dyn Session>,
    /// Body bytes that arrived together with the head.
    early: Vec<u8>,
    body_left: u64,
    /// It stays open after the reply, because it takes long to agree on the encryption again.
    keep: bool,
}

fn stopped() -> io::Error {
    io::Error::new(io::ErrorKind::ConnectionAborted, "stopped")
}

fn is_pause(error: &io::Error) -> bool {
    matches!(error.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut | io::ErrorKind::Interrupted)
}

impl Connection {
    pub fn new(session: Box<dyn Session>) -> io::Result<Self> {
        let socket = session.socket();
        socket.set_nonblocking(false)?;
        socket.set_read_timeout(Some(STEP))?;
        socket.set_write_timeout(Some(STEP))?;
        let _ = socket.set_nodelay(true);
        Ok(Self { session, early: Vec::new(), body_left: 0, keep: false })
    }

    /// Who asks.
    pub fn peer(&self) -> Ipv4Addr {
        match self.session.socket().peer_addr() {
            Ok(SocketAddr::V4(address)) => *address.ip(),
            _ => Ipv4Addr::UNSPECIFIED,
        }
    }

    /// As the address in the browser begins.
    pub fn scheme(&self) -> &'static str {
        if self.session.is_encrypted() { "https" } else { "http" }
    }

    /// `Ok(None)` means that this is not a request the server understands.
    pub fn read_request(&mut self, host: &mut dyn Host) -> io::Result<Option<Request>> {
        let mut head = Vec::with_capacity(1024);
        let end = loop {
            let mut part = [0; 1024];
            let count = self.receive(&mut part, host)?;
            if count == 0 {
                return Err(io::ErrorKind::UnexpectedEof.into());
            }
            let from = head.len().saturating_sub(3);
            head.extend_from_slice(&part[..count]);
            if let Some(at) = head[from..].windows(4).position(|w| w == b"\r\n\r\n") {
                break from + at;
            }
            if head.len() > MAX_HEAD {
                return Ok(None);
            }
        };
        self.early = head.split_off(end + 4);
        head.truncate(end);
        let request = std::str::from_utf8(&head).ok().and_then(Request::parse);
        self.body_left = request.as_ref().and_then(|r| r.length).unwrap_or(0);
        self.keep = request.as_ref().is_some_and(|r| r.keep && !r.chunked);
        Ok(request)
    }

    fn receive(&mut self, buffer: &mut [u8], host: &mut dyn Host) -> io::Result<usize> {
        let since = Instant::now();
        loop {
            if !host.tick() {
                return Err(stopped());
            }
            match self.session.read(buffer) {
                Err(error) if is_pause(&error) && since.elapsed() < STALL => {}
                result => return result,
            }
        }
    }

    /// Fills the buffer from the body; less only at its end.
    pub fn read_body(&mut self, buffer: &mut [u8], host: &mut dyn Host) -> io::Result<usize> {
        let wanted = self.body_left.min(buffer.len() as u64) as usize;
        let mut filled = self.early.len().min(wanted);
        buffer[..filled].copy_from_slice(&self.early[..filled]);
        self.early.drain(..filled);
        while filled < wanted {
            match self.receive(&mut buffer[filled..wanted], host)? {
                0 => return Err(io::ErrorKind::UnexpectedEof.into()),
                count => filled += count,
            }
        }
        self.body_left -= filled as u64;
        Ok(filled)
    }

    pub fn send(&mut self, mut bytes: &[u8], host: &mut dyn Host) -> io::Result<()> {
        let mut since = Instant::now();
        while !bytes.is_empty() {
            if !host.tick() {
                return Err(stopped());
            }
            match self.session.write(bytes) {
                Ok(0) => return Err(io::ErrorKind::WriteZero.into()),
                Ok(count) => {
                    bytes = &bytes[count..];
                    since = Instant::now();
                }
                Err(error) if is_pause(&error) && since.elapsed() < STALL => {}
                Err(error) => return Err(error),
            }
        }
        Ok(())
    }

    /// The pages of a book are made in the browser, with styles, pictures and fonts of their own. Scripts are not
    /// among them: only those of the app run. New firmware is on GitHub. The app asks the address with HTTPS whether the phone trusts it.
    pub fn head(&mut self, status: &str, headers: &str, host: &mut dyn Host) -> io::Result<()> {
        let secure = host.secure_address().unwrap_or_default();
        // What is left of a body would be taken for the next request.
        self.keep &= self.body_left == 0 && self.early.is_empty();
        let connection = if self.keep { KEEP } else { "Connection: close" };
        let head = format!(
            "HTTP/1.1 {status}\r\n{connection}\r\nX-Content-Type-Options: nosniff\r\n\
             Content-Security-Policy: default-src 'self'; connect-src 'self' https://raw.githubusercontent.com {secure}; style-src 'self' 'unsafe-inline' blob:; \
             img-src 'self' blob: data:; font-src blob: data:; media-src blob:; frame-src blob:; object-src 'none'; \
             frame-ancestors 'self'\r\n{headers}\r\n"
        );
        self.send(head.as_bytes(), host)
    }

    pub fn reply(&mut self, status: &str, kind: &str, body: &[u8], host: &mut dyn Host) -> io::Result<()> {
        let length = body.len();
        let headers = format!("Content-Type: {kind}\r\nContent-Length: {length}\r\nCache-Control: no-store\r\n");
        self.head(status, &headers, host)?;
        self.send(body, host)
    }

    /// Returns the connection if it stays open. If not, the client can still read an answer that was sent before it
    /// finished its own part.
    pub fn finish(mut self, host: &mut dyn Host) -> io::Result<Option<Box<dyn Session>>> {
        if self.keep {
            self.session.flush()?;
            self.session.socket().set_nonblocking(true)?;
            return Ok(Some(self.session));
        }
        self.session.end();
        let since = Instant::now();
        let mut rest = [0; 1024];
        while self.body_left > self.early.len() as u64 && since.elapsed() < Duration::from_secs(2) {
            match self.receive(&mut rest, host) {
                Ok(count @ 1..) => self.body_left = self.body_left.saturating_sub(count as u64),
                _ => break,
            }
        }
        Ok(None)
    }
}

/// A reply whose length is not known before it ends.
pub struct Chunks {
    buffer: Vec<u8>,
    result: io::Result<()>,
}

impl Chunks {
    const SIZE: usize = 1400;

    pub fn new() -> Self {
        Self { buffer: Vec::with_capacity(Self::SIZE), result: Ok(()) }
    }

    /// `false` once the client is gone.
    pub fn write(&mut self, mut bytes: &[u8], connection: &mut Connection, host: &mut dyn Host) -> bool {
        while !bytes.is_empty() && self.result.is_ok() {
            let count = bytes.len().min(Self::SIZE - self.buffer.len());
            self.buffer.extend_from_slice(&bytes[..count]);
            bytes = &bytes[count..];
            if self.buffer.len() == Self::SIZE {
                self.flush(connection, host);
            }
        }
        self.result.is_ok()
    }

    fn flush(&mut self, connection: &mut Connection, host: &mut dyn Host) {
        if self.buffer.is_empty() || self.result.is_err() {
            return;
        }
        let mut chunk = format!("{:x}\r\n", self.buffer.len()).into_bytes();
        chunk.append(&mut self.buffer);
        chunk.extend_from_slice(b"\r\n");
        self.result = connection.send(&chunk, host);
        self.buffer.reserve(Self::SIZE);
    }

    /// Without `complete` the reply stays unterminated, so the app sees an error, not half a list.
    pub fn end(mut self, complete: bool, connection: &mut Connection, host: &mut dyn Host) -> io::Result<()> {
        self.flush(connection, host);
        self.result?;
        if complete { connection.send(b"0\r\n\r\n", host) } else { Err(stopped()) }
    }
}

#[cfg(test)]
mod tests {
    use super::{Request, decode};

    #[test]
    fn decodes_queries() {
        assert_eq!(decode("%2FBooks%2F%C3%89t%C3%A9+1%2B1.epub").as_deref(), Some("/Books/Été 1+1.epub"));
        for bad in ["%", "%2", "%zz", "%ff"] {
            assert_eq!(decode(bad), None, "{bad}");
        }
    }

    #[test]
    fn parses_requests() {
        let request =
            Request::parse("PUT /api/file?path=%2Fa&x HTTP/1.1\r\nHOST: Picco.local\r\ncontent-length: 5").unwrap();
        assert_eq!((request.method.as_str(), request.path.as_str()), ("PUT", "/api/file"));
        assert_eq!(request.query("path"), Some("/a"));
        assert_eq!(request.query("x"), Some(""));
        assert_eq!(request.host, "picco.local");
        assert_eq!(request.length, Some(5));
        for bad in ["", "GET /", "GET http://x/ HTTP/1.1", "GET / HTTP/1.1\r\nContent-Length: 1\r\nContent-Length: 2"] {
            assert!(Request::parse(bad).is_none(), "{bad}");
        }
    }
}
