//! The web server of Paperside: it serves the iPhone app in `src/packages/apps/pwa` and the API behind it.
//!
//! The same code runs on the Picco and on a computer. Everything that differs, such as the SD
//! card and the settings, is behind [`Host`].

mod api;
mod assets;
mod http;
mod path;

use std::io;
use std::net::{TcpListener, TcpStream};
use std::time::{Duration, Instant};

/// Browsers open spare connections and leave them silent, so requests wait here until they talk.
const MAX_WAITING: usize = 6;
const SILENCE: Duration = Duration::from_secs(10);

/// A list that the app shows and edits. The host owns its JSON.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Document {
    Status = 0,
    Settings = 1,
    Wifi = 2,
    Catalogs = 3,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub name: String,
    pub size: u64,
    pub folder: bool,
}

/// What the server needs from the device. Paths are absolute and already clean.
pub trait Host {
    /// Called often during long work. `false` stops the current transfer.
    fn tick(&mut self) -> bool;
    /// The device's address while it runs its own hotspot.
    fn hotspot_address(&self) -> Option<String>;

    /// Writes the document as JSON. `false` if it is incomplete.
    fn read_document(&mut self, document: Document, out: &mut dyn FnMut(&[u8]) -> bool) -> bool;
    /// Applies a JSON change; the error is for the person using the app.
    fn update_document(&mut self, document: Document, json: &[u8]) -> Result<(), String>;
    fn delete_from_document(&mut self, document: Document, json: &[u8]) -> Result<(), String>;

    /// `true` for system files, which the server never touches.
    fn is_protected(&mut self, path: &str) -> bool;
    fn find(&mut self, path: &str) -> Option<Entry>;
    fn list(&mut self, folder: &str, each: &mut dyn FnMut(Entry) -> bool) -> bool;
    fn create_folder(&mut self, path: &str) -> bool;
    /// Renames a file or a folder.
    fn rename(&mut self, from: &str, to: &str) -> bool;
    /// Removes a file, or a folder with everything in it.
    fn remove(&mut self, path: &str) -> bool;

    /// One file is open at a time.
    fn open(&mut self, path: &str) -> bool;
    fn read(&mut self, buffer: &mut [u8]) -> Option<usize>;
    fn create(&mut self, path: &str) -> bool;
    fn write(&mut self, bytes: &[u8]) -> bool;
    /// `false` if the last bytes could not be written.
    fn close(&mut self) -> bool;
    /// Moves a finished upload to its place, over an older file if there is one.
    fn finish_upload(&mut self, part: &str, path: &str) -> bool;
}

pub struct Server {
    listener: TcpListener,
    waiting: Vec<(TcpStream, Instant)>,
}

impl Server {
    pub fn bind(address: &str) -> io::Result<Self> {
        let listener = TcpListener::bind(address)?;
        listener.set_nonblocking(true)?;
        Ok(Self { listener, waiting: Vec::new() })
    }

    pub fn port(&self) -> io::Result<u16> {
        Ok(self.listener.local_addr()?.port())
    }

    /// Answers at most one request and returns whether there was one. Never waits for a client.
    pub fn poll(&mut self, host: &mut dyn Host) -> bool {
        while let Ok((stream, _)) = self.listener.accept() {
            if stream.set_nonblocking(true).is_err() {
                continue;
            }
            if self.waiting.len() == MAX_WAITING {
                self.waiting.remove(0);
            }
            self.waiting.push((stream, Instant::now()));
        }
        let mut at = 0;
        while at < self.waiting.len() {
            let (stream, since) = &self.waiting[at];
            match stream.peek(&mut [0]) {
                Ok(1..) => {
                    let (stream, _) = self.waiting.remove(at);
                    // A broken connection ends only its own request.
                    let _ = api::serve(stream, host);
                    return true;
                }
                Err(error) if error.kind() == io::ErrorKind::WouldBlock && since.elapsed() < SILENCE => at += 1,
                _ => drop(self.waiting.remove(at)),
            }
        }
        false
    }
}
