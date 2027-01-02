use std::io::{self, Read, Write};
use std::net::{TcpListener, TcpStream, ToSocketAddrs};
use std::time::Duration;

const PATIENCE: Duration = Duration::from_millis(200);
const PAGE: &str = "<HTML><HEAD><TITLE>Success</TITLE></HEAD><BODY>Success</BODY></HTML>";

/// An iPhone asks for one page in every network, and by itself comes back only to those that have it. So the network of
/// Picco has it too, and nothing else.
pub struct Gate {
    listener: TcpListener,
}

impl Gate {
    pub fn bind(address: impl ToSocketAddrs) -> io::Result<Self> {
        let listener = TcpListener::bind(address)?;
        listener.set_nonblocking(true)?;
        Ok(Self { listener })
    }

    pub fn port(&self) -> io::Result<u16> {
        Ok(self.listener.local_addr()?.port())
    }

    /// Answers whoever has come, and does not wait for more.
    pub fn poll(&self) {
        while let Ok((stream, _)) = self.listener.accept() {
            // One that leaves early has lost only its own answer.
            let _ = answer(stream);
        }
    }
}

fn answer(mut stream: TcpStream) -> io::Result<()> {
    stream.set_nonblocking(false)?;
    stream.set_read_timeout(Some(PATIENCE))?;
    stream.set_write_timeout(Some(PATIENCE))?;
    let mut question = [0; 1024];
    let count = stream.read(&mut question)?;
    let asked = question[..count].starts_with(b"GET /hotspot-detect.html ");
    let (status, page) = if asked { ("200 OK", PAGE) } else { ("404 Not Found", "") };
    let length = page.len();
    let head = format!(
        "HTTP/1.1 {status}\r\nContent-Type: text/html\r\nContent-Length: {length}\r\nConnection: close\r\n\r\n"
    );
    stream.write_all(&[head.as_bytes(), page.as_bytes()].concat())
}
