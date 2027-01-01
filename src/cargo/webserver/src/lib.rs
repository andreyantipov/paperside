//! The web server of Paperside: it serves the iPhone app in `src/packages/apps/pwa` and the API behind it.
//!
//! The same code runs on the Picco and on a computer. Everything that differs, such as the SD
//! card and the settings, is behind [`Host`].

mod api;
mod apps;
mod assets;
mod documents;
mod files;
mod http;
mod library;
mod path;
mod place;
mod profile;
mod session;

use std::io;
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::time::{Duration, Instant};

pub use api::{delete_book, start_over};
pub use apps::{FOLDER as APPS, GONE, Installed, gone};
pub use profile::OwnNetwork;
pub use session::{Session, State};

/// Browsers open spare connections and leave them silent, so requests wait here until they talk.
const MAX_WAITING: usize = 6;
const SILENCE: Duration = Duration::from_secs(10);
/// After this, one that is silent makes room for another. Before, its request may still be on its way.
const GRACE: Duration = Duration::from_millis(500);

/// A setting of the reader, in the words of its own screens.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Setting {
    pub key: String,
    pub name: String,
    pub category: String,
    /// The switch on the side of the reader sets it, and nothing else can.
    pub locked: bool,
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hold {
    Held,
    /// Held as well, but the book is open, or one in this folder is. Only its place can change.
    Open,
    /// The reader has something else to do. Nothing is held.
    Busy,
}

/// What the server needs from the device. Paths are absolute and already clean.
pub trait Host: BookFiles {
    /// Called often during long work. `false` stops the current transfer.
    fn tick(&mut self) -> bool;
    /// The app has asked something, so somebody has it open.
    fn question(&mut self, from: Ipv4Addr);
    /// Keeps the reader from its books and settings until `release`, for a change to `path` or to none of them.
    fn hold(&mut self, path: Option<&str>) -> Hold;
    fn release(&mut self);
    /// Where the server is reached with HTTPS, such as `https://paperside.local`.
    fn secure_address(&mut self) -> Option<String>;
    /// The certificate that a phone has to trust before that, in DER.
    fn certificate(&mut self) -> Option<Vec<u8>>;
    /// The network that the reader has opened itself, if this phone is in it. Then it knows the password already, and
    /// nobody else may ever get it.
    fn own_network(&mut self, phone: Ipv4Addr) -> Option<OwnNetwork>;
    /// Starts to encrypt a connection, which does not block.
    fn encrypt(&mut self, stream: TcpStream) -> Option<Box<dyn Session>>;

    fn version(&mut self) -> String;
    /// New firmware is on its way, which takes a while. With `false` it has stopped, and nothing will come of it.
    fn receiving(&mut self, comes: bool);
    /// Checks the firmware in this file and starts it soon after the answer, or tells what is wrong with it.
    fn install(&mut self, firmware: &str) -> Result<(), String>;
    /// The apps that did not come with the reader.
    fn apps(&mut self) -> Vec<Installed>;
    /// Checks the app in this file and puts it where the others are, or tells what is wrong with it.
    fn install_app(&mut self, file: &str) -> Result<(), String>;
    /// Another app is there, or one is gone.
    fn apps_changed(&mut self);
    /// A phone has written or removed this file of an app.
    fn text_changed(&mut self, app: &str, name: &str);
    /// In percent.
    fn battery(&mut self) -> u8;
    /// Seconds since 1970, how many minutes the phone is before UTC, and the same in half a year.
    fn set_clock(&mut self, seconds: i64, offset: i32, later: i32);
    /// The Wi-Fi network that the reader is in.
    fn network(&mut self) -> String;
    /// The book that is read on it, or was last. Asked at any time, so not from what the reader works with.
    fn reading(&mut self) -> String;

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

    /// One file is open at a time. Reading begins `from` so many bytes after its start.
    fn open(&mut self, path: &str, from: u64) -> bool;
    fn read(&mut self, buffer: &mut [u8]) -> Option<usize>;
    /// Opens a file to write at its end, and makes a new one if `new` is set.
    fn create(&mut self, path: &str, new: bool) -> bool;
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
    /// Puts `part` in the place of `file`, which says where the reading stopped, and drops the pages that were laid
    /// out for it. An open book first has to be closed, and is opened again there.
    fn replace_place(&mut self, pages: &str, part: &str, file: &str) -> bool;
}

pub struct Server {
    listener: TcpListener,
    secure_listener: Option<TcpListener>,
    waiting: Vec<Client>,
}

struct Client {
    session: Box<dyn Session>,
    state: State,
    /// When it came into this state.
    since: Instant,
}

impl Client {
    /// One that still agrees on the encryption has a request to make, so it keeps its place. It may also have come
    /// while the server was busy with another.
    fn can_leave(&mut self) -> bool {
        self.state == State::Silent
            && self.since.elapsed() > GRACE
            && !matches!(self.session.state(), Ok(State::Talking))
    }
}

fn listen(address: &str) -> io::Result<TcpListener> {
    let listener = TcpListener::bind(address)?;
    listener.set_nonblocking(true)?;
    Ok(listener)
}

impl Server {
    pub fn bind(address: &str) -> io::Result<Self> {
        Ok(Self { listener: listen(address)?, secure_listener: None, waiting: Vec::new() })
    }

    /// Also answers with HTTPS, at another address.
    pub fn bind_secure(&mut self, address: &str) -> io::Result<()> {
        self.secure_listener = Some(listen(address)?);
        Ok(())
    }

    pub fn port(&self) -> io::Result<u16> {
        Ok(self.listener.local_addr()?.port())
    }

    pub fn secure_port(&self) -> io::Result<u16> {
        let listener = self.secure_listener.as_ref().ok_or(io::ErrorKind::NotConnected)?;
        Ok(listener.local_addr()?.port())
    }

    /// Answers at most one request and returns whether there was one. Never waits for a client.
    pub fn poll(&mut self, host: &mut dyn Host) -> bool {
        self.accept(host);
        let mut at = 0;
        while at < self.waiting.len() {
            let client = &mut self.waiting[at];
            match client.session.state() {
                Ok(State::Talking) => {
                    let client = self.waiting.remove(at);
                    // A broken connection ends only its own request.
                    if let Ok(Some(session)) = api::serve(client.session, host) {
                        self.waiting.push(Client { session, state: State::Silent, since: Instant::now() });
                    }
                    return true;
                }
                Ok(state) if client.since.elapsed() < SILENCE => {
                    if client.state != state {
                        (client.state, client.since) = (state, Instant::now());
                    }
                    at += 1;
                }
                _ => drop(self.waiting.remove(at)),
            }
        }
        false
    }

    fn accept(&mut self, host: &mut dyn Host) {
        loop {
            let leaves = self.waiting.iter_mut().position(Client::can_leave);
            if self.waiting.len() == MAX_WAITING && leaves.is_none() {
                return;
            }
            let session = if let Ok((stream, _)) = self.listener.accept() {
                stream.set_nonblocking(true).is_ok().then(|| Box::new(stream) as Box<dyn Session>)
            } else if let Some(Ok((stream, _))) = self.secure_listener.as_ref().map(TcpListener::accept) {
                stream.set_nonblocking(true).is_ok().then(|| host.encrypt(stream)).flatten()
            } else {
                return;
            };
            let Some(session) = session else { continue };
            if self.waiting.len() == MAX_WAITING
                && let Some(leaves) = leaves
            {
                self.waiting.remove(leaves);
            }
            let state = if session.is_encrypted() { State::Greeting } else { State::Silent };
            self.waiting.push(Client { session, state, since: Instant::now() });
        }
    }
}
