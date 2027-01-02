//! The small part of HTTP/1.1 that the app needs: one request, one reply.

use std::io;
use std::time::{Duration, Instant};

use crate::{Host, Stream};

const MAX_HEAD: usize = 8 * 1024;
const STALL: Duration = Duration::from_secs(10);

pub struct Request {
    pub method: String,
    pub path: String,
    query: Vec<(String, String)>,
    pub length: Option<u64>,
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
        let mut request = Self { method: method.into(), path: path.into(), query: Vec::new(), length: None };
        for pair in query.split('&').filter(|pair| !pair.is_empty()) {
            let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
            request.query.push((decode(key)?, decode(value)?));
        }
        for line in lines.filter(|line| !line.is_empty()) {
            let (name, value) = line.split_once(':')?;
            let value = value.trim();
            match name.to_ascii_lowercase().as_str() {
                "content-length" => {
                    let length = value.parse().ok()?;
                    if request.length.is_some_and(|old| old != length) {
                        return None;
                    }
                    request.length = Some(length);
                }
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

pub struct Connection<'a> {
    stream: &'a mut dyn Stream,
    /// Body bytes that arrived together with the head.
    early: Vec<u8>,
    body_left: u64,
}

fn stopped() -> io::Error {
    io::Error::new(io::ErrorKind::ConnectionAborted, "stopped")
}

fn is_pause(error: &io::Error) -> bool {
    matches!(error.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut | io::ErrorKind::Interrupted)
}

impl<'a> Connection<'a> {
    pub fn new(stream: &'a mut dyn Stream) -> Self {
        Self { stream, early: Vec::new(), body_left: 0 }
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
        Ok(request)
    }

    fn receive(&mut self, buffer: &mut [u8], host: &mut dyn Host) -> io::Result<usize> {
        let since = Instant::now();
        loop {
            if !host.tick() {
                return Err(stopped());
            }
            match self.stream.read(buffer) {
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
            match self.stream.write(bytes) {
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

    pub fn head(&mut self, status: &str, headers: &str, host: &mut dyn Host) -> io::Result<()> {
        self.send(format!("HTTP/1.1 {status}\r\n{headers}\r\n").as_bytes(), host)
    }

    pub fn reply(&mut self, status: &str, kind: &str, body: &[u8], host: &mut dyn Host) -> io::Result<()> {
        let length = body.len();
        let headers = format!("Content-Type: {kind}\r\nContent-Length: {length}\r\n");
        self.head(status, &headers, host)?;
        self.send(body, host)
    }
}

/// A reply whose length is not known before it ends, sent in larger parts than it is written in.
pub struct Parts {
    buffer: Vec<u8>,
    result: io::Result<()>,
}

impl Parts {
    const SIZE: usize = 4096;

    pub fn new() -> Self {
        Self { buffer: Vec::with_capacity(Self::SIZE), result: Ok(()) }
    }

    /// `false` once the phone is gone.
    pub fn write(&mut self, bytes: &[u8], connection: &mut Connection, host: &mut dyn Host) -> bool {
        self.buffer.extend_from_slice(bytes);
        if self.buffer.len() >= Self::SIZE && self.result.is_ok() {
            self.result = connection.send(&self.buffer, host);
            self.buffer.clear();
        }
        self.result.is_ok()
    }

    /// Without `complete` it is an error, so the app never takes half a list for all of it.
    pub fn end(self, complete: bool, connection: &mut Connection, host: &mut dyn Host) -> io::Result<()> {
        self.result?;
        connection.send(&self.buffer, host)?;
        if complete { Ok(()) } else { Err(stopped()) }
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
        assert_eq!(request.length, Some(5));
        for bad in ["", "GET /", "GET http://x/ HTTP/1.1", "GET / HTTP/1.1\r\nContent-Length: 1\r\nContent-Length: 2"] {
            assert!(Request::parse(bad).is_none(), "{bad}");
        }
    }
}
