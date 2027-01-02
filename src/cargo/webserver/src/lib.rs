//! What Picco answers to the iPhone app in `src/packages/apps/pwa`. How the two reach each other is in `paperside-link`.
//!
//! The same code runs on the Picco and on a computer. Everything that differs, such as the SD
//! card and the settings, is behind [`Host`].

mod api;
mod apps;
mod documents;
mod files;
mod http;
mod library;
mod path;
mod place;

use std::io::{Read, Write};

pub use api::{answer, delete_book, start_over};
pub use apps::{FOLDER as APPS, GONE, Installed, gone};

/// The way to a phone for one question. After a timeout the same `read` or `write` can be tried again.
pub trait Stream: Read + Write {}
impl<T: Read + Write> Stream for T {}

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
    /// Keeps the reader from its books and settings until `release`, for a change to `path` or to none of them.
    fn hold(&mut self, path: Option<&str>) -> Hold;
    fn release(&mut self);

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
