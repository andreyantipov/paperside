use std::io::{self, Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::time::Duration;

pub struct Listener(TcpListener);

impl Listener {
    pub fn bind(address: &str) -> io::Result<Self> {
        let listener = TcpListener::bind(address)?;
        listener.set_nonblocking(true)?;
        Ok(Self(listener))
    }

    #[allow(dead_code, reason = "the example is told its port")]
    pub fn port(&self) -> u16 {
        self.0.local_addr().unwrap().port()
    }

    /// Nothing if nobody asks right now.
    pub fn accept(&self) -> Option<Socket> {
        self.0.accept().ok().map(|(stream, _)| Socket::new(stream))
    }
}

/// One question over HTTP, in place of the channel that a phone has.
pub struct Socket(TcpStream);

impl Socket {
    fn new(stream: TcpStream) -> Self {
        stream.set_nonblocking(false).unwrap();
        stream.set_read_timeout(Some(Duration::from_millis(250))).unwrap();
        Self(stream)
    }
}

impl Read for Socket {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        self.0.read(buffer)
    }
}

impl Write for Socket {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.write(bytes)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.0.flush()
    }
}

impl Drop for Socket {
    /// What is left unread would take the answer away from the other side.
    fn drop(&mut self) {
        let _ = self.0.shutdown(Shutdown::Write);
        while matches!(self.0.read(&mut [0; 1024]), Ok(1..)) {}
    }
}
