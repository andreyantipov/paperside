//! A reader made of a folder on this computer, for the tests and for `pnpm run grid`.

pub mod encryption;

use std::fs::{self, File};
use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::PathBuf;

use encryption::Encryption;
use paperside_webserver::{BookFiles, Catalog, Entry, Host, Network, NewValue, Session, Setting, Value};

pub struct Folder {
    root: PathBuf,
    file: Option<File>,
    pub hotspot: Option<String>,
    pub secure_address: Option<String>,
    encryption: Encryption,
    pub settings: Vec<Setting>,
    pub networks: Vec<Network>,
    pub catalogs: Vec<Catalog>,
    pub recent: Vec<String>,
    pub last_book: String,
}

impl Folder {
    pub fn new(root: PathBuf) -> Self {
        let setting = |key: &str, name: &str, category: &str, value| Setting {
            key: key.into(),
            name: name.into(),
            category: category.into(),
            value,
        };
        let sizes = ["Small", "Medium", "Large"].map(String::from).into();
        Self {
            root,
            file: None,
            hotspot: None,
            secure_address: None,
            encryption: Encryption::new(),
            settings: vec![
                setting("nightMode", "Night mode", "Display", Value::Toggle(0)),
                setting("fontSize", "Font size", "Reader", Value::Choice { value: 1, options: sizes }),
                setting("margin", "Margin", "Reader", Value::Number { value: 10, min: 0, max: 40, step: 5 }),
                setting("owner", "Owner", "System", Value::Text { value: "Ann".into(), most: Some(8) }),
            ],
            networks: vec![Network { ssid: "Home".into(), has_password: true }],
            catalogs: vec![Catalog {
                name: "Gutenberg".into(),
                url: "https://m.gutenberg.org/ebooks.opds/".into(),
                username: String::new(),
                password: String::new(),
            }],
            recent: Vec::new(),
            last_book: String::new(),
        }
    }

    fn at(&self, path: &str) -> PathBuf {
        self.root.join(path.trim_start_matches('/'))
    }
}

impl Host for Folder {
    fn tick(&mut self) -> bool {
        true
    }
    fn hotspot_address(&self) -> Option<String> {
        self.hotspot.clone()
    }
    fn secure_address(&mut self) -> Option<String> {
        self.secure_address.clone()
    }
    fn certificate(&mut self) -> Option<Vec<u8>> {
        Some(self.encryption.certificate.clone())
    }
    fn encrypt(&mut self, stream: TcpStream) -> Option<Box<dyn Session>> {
        self.encryption.open(stream)
    }
    fn version(&mut self) -> String {
        "dev".into()
    }
    fn battery(&mut self) -> u8 {
        82
    }
    fn network(&mut self) -> String {
        "Home".into()
    }
    fn settings(&mut self, each: &mut dyn FnMut(Setting) -> Option<NewValue>) {
        for setting in &mut self.settings {
            match (each(setting.clone()), &mut setting.value) {
                (Some(NewValue::Text(next)), Value::Text { value, .. }) => *value = next,
                (
                    Some(NewValue::Number(next)),
                    Value::Toggle(value) | Value::Choice { value, .. } | Value::Number { value, .. },
                ) => *value = next,
                _ => {}
            }
        }
    }
    fn save_settings(&mut self) {}
    fn networks(&mut self) -> Vec<Network> {
        self.networks.clone()
    }
    fn add_network(&mut self, ssid: &str, password: &str) -> bool {
        self.networks.push(Network { ssid: ssid.into(), has_password: !password.is_empty() });
        true
    }
    fn remove_network(&mut self, index: usize) -> bool {
        index < self.networks.len() && {
            self.networks.remove(index);
            true
        }
    }
    fn catalogs(&mut self) -> Vec<Catalog> {
        self.catalogs.clone()
    }
    fn add_catalog(&mut self, catalog: &Catalog) -> bool {
        self.catalogs.push(catalog.clone());
        true
    }
    fn remove_catalog(&mut self, index: usize) -> bool {
        index < self.catalogs.len() && {
            self.catalogs.remove(index);
            true
        }
    }
    fn is_protected(&mut self, path: &str) -> bool {
        path.split('/').any(|name| name.starts_with('.'))
    }
    fn find(&mut self, path: &str) -> Option<Entry> {
        let data = fs::metadata(self.at(path)).ok()?;
        let name = path.rsplit('/').next()?.into();
        Some(entry(name, &data))
    }
    fn list(&mut self, folder: &str, each: &mut dyn FnMut(Entry) -> bool) -> bool {
        let Ok(items) = fs::read_dir(self.at(folder)) else { return false };
        for item in items.flatten() {
            let Ok(data) = item.metadata() else { continue };
            let name = item.file_name().to_string_lossy().into_owned();
            if !each(entry(name, &data)) {
                break;
            }
        }
        true
    }
    fn create_folder(&mut self, path: &str) -> bool {
        fs::create_dir(self.at(path)).is_ok()
    }
    fn rename(&mut self, from: &str, to: &str) -> bool {
        fs::rename(self.at(from), self.at(to)).is_ok()
    }
    fn remove_folder(&mut self, path: &str) -> bool {
        fs::remove_dir(self.at(path)).is_ok()
    }
    fn replace_file(&mut self, part: &str, path: &str) -> bool {
        self.rename(part, path)
    }
    fn open(&mut self, path: &str) -> bool {
        self.file = File::open(self.at(path)).ok();
        self.file.is_some()
    }
    fn read(&mut self, buffer: &mut [u8]) -> Option<usize> {
        self.file.as_mut()?.read(buffer).ok()
    }
    fn create(&mut self, path: &str) -> bool {
        self.file = File::create(self.at(path)).ok();
        self.file.is_some()
    }
    fn write(&mut self, bytes: &[u8]) -> bool {
        self.file.as_mut().is_some_and(|file| file.write_all(bytes).is_ok())
    }
    fn close(&mut self) -> bool {
        self.file.take().is_some()
    }
}

/// What is kept about a book is in the hidden folder, under its path with other separators.
fn kept(kind: &str, path: &str) -> Option<String> {
    path.ends_with(".epub").then(|| format!("/.crosspoint/{kind}{}", path.replace('/', "_")))
}

fn entry(name: String, data: &fs::Metadata) -> Entry {
    Entry { hidden: name.starts_with('.'), name, size: data.len(), folder: data.is_dir() }
}

impl BookFiles for Folder {
    fn is_book(&mut self, path: &str) -> bool {
        path.ends_with(".epub")
    }
    fn cache_of(&mut self, path: &str) -> Option<String> {
        kept("cache", path)
    }
    fn new_cache_of(&mut self, path: &str) -> Option<String> {
        kept("cache", path)
    }
    fn bookmarks_of(&mut self, path: &str) -> Option<String> {
        kept("bookmarks", path)
    }
    fn rename_with_clippings(&mut self, from: &str, to: &str) -> bool {
        self.rename(from, to)
    }
    fn remove_file(&mut self, path: &str) -> bool {
        self.forget_cache(path);
        fs::remove_file(self.at(path)).is_ok()
    }
    fn forget_cache(&mut self, path: &str) {
        if let Some(cache) = kept("cache", path) {
            let _ = fs::remove_dir_all(self.at(&cache));
        }
    }
    fn recent_book_moved(&mut self, from: &str, to: &str, _: &str, _: &str) {
        for book in self.recent.iter_mut().filter(|book| *book == from) {
            *book = to.into();
        }
    }
    fn last_book(&mut self) -> String {
        self.last_book.clone()
    }
    fn set_last_book(&mut self, path: &str) {
        self.last_book = path.into();
    }
    fn sleep_image_changed(&mut self, _: &str) {}
    fn library_changed(&mut self) {}
}
