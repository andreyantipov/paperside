use std::ffi::c_void;
use std::io::{self, Read, Write};
use std::net::{Shutdown, TcpStream};
use std::os::fd::AsRawFd;

use paperside_webserver::{Session, State};

const PAUSE: i32 = -1;

unsafe extern "C" {
    fn ps_session_open(socket: i32) -> *mut c_void;
    fn ps_session_state(session: *mut c_void) -> i32;
    fn ps_session_read(session: *mut c_void, buffer: *mut u8, length: usize) -> i32;
    fn ps_session_write(session: *mut c_void, bytes: *const u8, length: usize) -> i32;
    fn ps_session_end(session: *mut c_void);
    fn ps_session_close(session: *mut c_void);
}

/// A connection that the firmware encrypts.
pub(super) struct Encrypted {
    /// Never null, and closed only by `drop`.
    session: *mut c_void,
    socket: TcpStream,
}

impl Encrypted {
    pub(super) fn open(socket: TcpStream) -> Option<Self> {
        // SAFETY: the socket stays open for as long as the session, which is closed first.
        let session = unsafe { ps_session_open(socket.as_raw_fd()) };
        (!session.is_null()).then_some(Self { session, socket })
    }
}

fn result(count: i32) -> io::Result<usize> {
    let kind = if count == PAUSE { io::ErrorKind::WouldBlock } else { io::ErrorKind::ConnectionAborted };
    usize::try_from(count).map_err(|_| kind.into())
}

// SAFETY of every call below: the session is open, and pointers come from live slices.
impl Read for Encrypted {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        result(unsafe { ps_session_read(self.session, buffer.as_mut_ptr(), buffer.len()) })
    }
}

impl Write for Encrypted {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        result(unsafe { ps_session_write(self.session, bytes.as_ptr(), bytes.len()) })
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl Session for Encrypted {
    fn socket(&self) -> &TcpStream {
        &self.socket
    }
    fn state(&mut self) -> io::Result<State> {
        match unsafe { ps_session_state(self.session) } {
            0 => Ok(State::Greeting),
            1 => Ok(State::Silent),
            2 => Ok(State::Talking),
            _ => Err(io::ErrorKind::ConnectionAborted.into()),
        }
    }
    fn is_encrypted(&self) -> bool {
        true
    }
    fn end(&mut self) {
        unsafe { ps_session_end(self.session) }
        let _ = self.socket.shutdown(Shutdown::Write);
    }
}

impl Drop for Encrypted {
    fn drop(&mut self) {
        unsafe { ps_session_close(self.session) }
    }
}
