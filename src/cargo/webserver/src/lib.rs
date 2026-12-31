//! The web server of Paperside: it serves the iPhone app in `src/packages/apps/pwa` and the API behind it.
//!
//! The same code runs on the Picco and on a computer. Everything that differs, such as the SD
//! card and the settings, is behind [`Host`].

mod api;
mod assets;
mod documents;
mod files;
mod http;
mod path;
mod place;

use std::io;
use std::net::{TcpListener, TcpStream};
use std::time::{Duration, Instant};

/// Browsers open spare connections and leave them silent, so requests wait here until they talk.
const MAX_WAITING: usize = 6;
const SILENCE: Duration = Duration::from_secs(10);

/// A setting of the reader, in the words of its own screens.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Setting {
    pub key: String,
    pub name: String,
    pub category: String,
    pub value: Value,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Value {
    Toggle(i32),
    Choice {
        value: i32,
        options: Vec<String>,
    },
    Number {
        value: i32,
        min: i32,
        max: i32,
        step: i32,
    },
    /// `most` is in bytes; without it the reader keeps any text.
    Text {
        value: String,
        most: Option<usize>,
    },
}

/// A toggle takes 0 or 1, a choice the place of an option in its list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NewValue {
    Number(i32),
    Text(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Network {
    pub ssid: String,
    pub has_password: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Catalog {
    pub name: String,
    pub url: String,
    pub username: String,
    pub password: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub name: String,
    pub size: u64,
    pub folder: bool,
    /// A system file, which the app never sees.
    pub hidden: bool,
}

/// What the server needs from the device. Paths are absolute and already clean.
pub trait Host: BookFiles {
    /// Called often during long work. `false` stops the current transfer.
    fn tick(&mut self) -> bool;
    /// The device's address while it runs its own hotspot.
    fn hotspot_address(&self) -> Option<String>;

    fn version(&mut self) -> String;
    /// In percent.
    fn battery(&mut self) -> u8;
    /// The Wi-Fi network that the reader is in.
    fn network(&mut self) -> String;

    /// Goes through the settings that the app may show; what `each` returns becomes the value.
    fn settings(&mut self, each: &mut dyn FnMut(Setting) -> Option<NewValue>);
    fn save_settings(&mut self);
    fn networks(&mut self) -> Vec<Network>;
    /// `false` if there is no room.
    fn add_network(&mut self, ssid: &str, password: &str) -> bool;
    fn remove_network(&mut self, index: usize) -> bool;
    fn catalogs(&mut self) -> Vec<Catalog>;
    /// `false` if there is no room.
    fn add_catalog(&mut self, catalog: &Catalog) -> bool;
    fn remove_catalog(&mut self, index: usize) -> bool;

    /// `true` for system files, which the server never touches.
    fn is_protected(&mut self, path: &str) -> bool;
    fn find(&mut self, path: &str) -> Option<Entry>;
    /// Goes through everything in a folder until `each` returns `false`.
    fn list(&mut self, folder: &str, each: &mut dyn FnMut(Entry) -> bool) -> bool;
    fn create_folder(&mut self, path: &str) -> bool;
    fn rename(&mut self, from: &str, to: &str) -> bool;
    /// The folder has to be empty.
    fn remove_folder(&mut self, path: &str) -> bool;
    /// Puts `part` in the place of the file at `path`, if there is one.
    fn replace_file(&mut self, part: &str, path: &str) -> bool;

    /// One file is open at a time.
    fn open(&mut self, path: &str) -> bool;
    fn read(&mut self, buffer: &mut [u8]) -> Option<usize>;
    fn create(&mut self, path: &str) -> bool;
    fn write(&mut self, bytes: &[u8]) -> bool;
    /// `false` if the last bytes could not be written.
    fn close(&mut self) -> bool;
}

/// What the reader keeps about its books, most of it under names that are made from their paths.
pub trait BookFiles {
    fn is_book(&mut self, path: &str) -> bool;
    /// The folder with what was made from a book, for a file that can have one.
    fn cache_of(&mut self, path: &str) -> Option<String>;
    /// The one that a book gets when it comes to this path.
    fn new_cache_of(&mut self, path: &str) -> Option<String>;
    fn bookmarks_of(&mut self, path: &str) -> Option<String>;
    /// Renames a file or a folder, and moves the clippings of its books.
    fn rename_with_clippings(&mut self, from: &str, to: &str) -> bool;
    /// Removes a file with its cache and its clippings.
    fn remove_file(&mut self, path: &str) -> bool;
    fn forget_cache(&mut self, path: &str);
    fn recent_book_moved(&mut self, from: &str, to: &str, old_cache: &str, new_cache: &str);
    /// The book that was open last, and opens again after a restart.
    fn last_book(&mut self) -> String;
    fn set_last_book(&mut self, path: &str);
    /// It may be a picture of the sleep screen, which is kept converted.
    fn sleep_image_changed(&mut self, path: &str);
    /// The list of all books has to be made again.
    fn library_changed(&mut self);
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
