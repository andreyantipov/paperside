use std::io::{self, Read, Write};
use std::net::{Shutdown, TcpStream};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// The two sides still agree on how to encrypt.
    Greeting,
    /// The client can talk, but has said nothing yet.
    Silent,
    Talking,
}

/// A connection to a client, encrypted or not. After a timeout the same `read` or `write` can be tried again.
pub trait Session: Read + Write {
    fn socket(&self) -> &TcpStream;
    /// Goes on as far as it can without waiting. An error means that the client is gone.
    fn state(&mut self) -> io::Result<State>;
    fn is_encrypted(&self) -> bool;
    /// Tells the client that this was all.
    fn end(&mut self) {
        let _ = self.socket().shutdown(Shutdown::Write);
    }
}

impl Session for TcpStream {
    fn socket(&self) -> &TcpStream {
        self
    }
    fn state(&mut self) -> io::Result<State> {
        match self.peek(&mut [0]) {
            Ok(1..) => Ok(State::Talking),
            Ok(0) => Err(io::ErrorKind::UnexpectedEof.into()),
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => Ok(State::Silent),
            Err(error) => Err(error),
        }
    }
    fn is_encrypted(&self) -> bool {
        false
    }
}
