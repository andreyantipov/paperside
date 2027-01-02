//! A reader made of a folder on this computer, for the tests and for `pnpm run grid`.

pub mod encryption;

use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom, Write};
use std::net::{Ipv4Addr, TcpStream};
use std::path::PathBuf;

use encryption::Encryption;
use paperside_webserver::{
    APPS, BookFiles, Catalog, Entry, Hold, Host, Installed, Network, NewValue, OwnNetwork, Session, Setting, Value,
};

pub struct Folder {
    root: PathBuf,
    file: Option<File>,
    /// The book that is open, and what stands in the way of a change.
    pub open: String,
    pub busy: bool,
    pub questions: u32,
    held: bool,
    pub secure_address: Option<String>,
    encryption: Encryption,
    pub own_network: Option<OwnNetwork>,
    pub settings: Vec<Setting>,
    pub networks: Vec<Network>,
    pub catalogs: Vec<Catalog>,
    pub recent: Vec<String>,
    pub last_book: String,
    pub installed: Vec<u8>,
    pub receiving: bool,
    /// The files of apps that a phone has changed.
    pub texts: Vec<String>,
}

impl Folder {
    pub fn new(root: PathBuf) -> Self {
        let setting = |key: &str, name: &str, category: &str, value| Setting {
            key: key.into(),
            name: name.into(),
            category: category.into(),
            locked: key == "light",
            value,
        };
        let sizes = ["Small", "Medium", "Large"].map(String::from).into();
        Self {
            root,
            file: None,
            open: String::new(),
            busy: false,
            questions: 0,
            held: false,
            secure_address: None,
            encryption: Encryption::new(),
            own_network: None,
            settings: vec![
                setting("nightMode", "Night mode", "Display", Value::Toggle(0)),
                setting("fontSize", "Font size", "Reader", Value::Choice { value: 1, options: sizes }),
                setting("margin", "Margin", "Reader", Value::Number { value: 10, min: 0, max: 40, step: 5 }),
                setting("light", "Frontlight", "Frontlight", Value::Toggle(1)),
                setting(
                    "brightness",
                    "Brightness",
                    "Frontlight",
                    Value::Number { value: 50, min: 0, max: 100, step: 5 },
                ),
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
            installed: Vec::new(),
            receiving: false,
            texts: Vec::new(),
        }
    }

    fn at(&self, path: &str) -> PathBuf {
        self.root.join(path.trim_start_matches('/'))
    }

    /// The reader works at the same time, so what it uses only changes while it is held.
    fn changes(&self, path: &str) {
        assert!(self.held || path.starts_with("/.paperside/"), "{path} is changed while the reader may use it");
    }
}

impl Host for Folder {
    fn tick(&mut self) -> bool {
        true
    }
    fn question(&mut self, from: Ipv4Addr) {
        assert!(from.is_loopback());
        self.questions += 1;
    }
    fn hold(&mut self, path: Option<&str>) -> Hold {
        assert!(!self.held, "the reader is held twice");
        self.held = !self.busy;
        match path {
            _ if self.busy => Hold::Busy,
            Some(path) if self.open == path || self.open.starts_with(&format!("{path}/")) => Hold::Open,
            _ => Hold::Held,
        }
    }
    fn release(&mut self) {
        assert!(self.held, "nothing is held");
        self.held = false;
    }
    fn secure_address(&mut self) -> Option<String> {
        self.secure_address.clone()
    }
    fn certificate(&mut self) -> Option<Vec<u8>> {
        Some(self.encryption.certificate.clone())
    }
    fn own_network(&mut self, _: Ipv4Addr) -> Option<OwnNetwork> {
        self.own_network.clone()
    }
    fn encrypt(&mut self, stream: TcpStream) -> Option<Box<dyn Session>> {
        self.encryption.open(stream)
    }
    fn version(&mut self) -> String {
        // An update in the tests is this byte and its version.
        match self.installed.strip_prefix(b"\xe9 ") {
            Some(version) => String::from_utf8_lossy(version).into(),
            None => "0.1.0".into(),
        }
    }
    fn receiving(&mut self, comes: bool) {
        self.receiving = comes;
    }
    fn install(&mut self, firmware: &str) -> Result<(), String> {
        self.changes("the firmware");
        let bytes = fs::read(self.at(firmware)).unwrap();
        // As every image for this chip begins.
        if bytes.first() != Some(&0xe9) {
            return Err("This is no firmware for Picco".into());
        }
        self.installed = bytes;
        Ok(())
    }
    /// An app in the tests is a file with its id, its name and its version.
    fn apps(&mut self) -> Vec<Installed> {
        let Ok(files) = fs::read_dir(self.at(APPS)) else { return Vec::new() };
        let files = files.flatten().filter(|file| file.path().extension().is_some_and(|kind| kind == "wasm"));
        let mut apps: Vec<_> = files.filter_map(|file| installed(&fs::read_to_string(file.path()).ok()?)).collect();
        apps.sort_by(|one, other| one.id.cmp(&other.id));
        apps
    }
    fn install_app(&mut self, file: &str) -> Result<(), String> {
        let app = fs::read_to_string(self.at(file)).ok().and_then(|text| installed(&text));
        let app = app.ok_or("This is no app for Picco")?;
        self.changes(APPS);
        fs::rename(self.at(file), self.at(&format!("{APPS}/{}.wasm", app.id))).map_err(|error| error.to_string())
    }
    fn apps_changed(&mut self) {}
    fn text_changed(&mut self, app: &str, name: &str) {
        self.texts.push(format!("{app}/{name}"));
    }
    fn set_clock(&mut self, seconds: i64, offset: i32, later: i32) {
        fs::write(self.root.join("clock"), format!("{seconds} {offset} {later}")).unwrap();
    }
    fn battery(&mut self) -> u8 {
        82
    }
    fn network(&mut self) -> String {
        "Home".into()
    }
    fn reading(&mut self) -> String {
        self.last_book.clone()
    }
    fn settings(&mut self, each: &mut dyn FnMut(Setting) -> Option<NewValue>) {
        self.changes("the settings");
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
        self.changes("the networks");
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
        self.changes("the catalogs");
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
        self.changes(from);
        fs::rename(self.at(from), self.at(to)).is_ok()
    }
    fn remove_folder(&mut self, path: &str) -> bool {
        self.changes(path);
        fs::remove_dir(self.at(path)).is_ok()
    }
    fn replace_file(&mut self, part: &str, path: &str) -> bool {
        self.changes(path);
        self.rename(part, path)
    }
    fn open(&mut self, path: &str, from: u64) -> bool {
        self.file = File::open(self.at(path)).ok();
        self.file.as_mut().is_some_and(|file| file.seek(SeekFrom::Start(from)).is_ok())
    }
    fn read(&mut self, buffer: &mut [u8]) -> Option<usize> {
        self.file.as_mut()?.read(buffer).ok()
    }
    fn create(&mut self, path: &str, new: bool) -> bool {
        let mut options = File::options();
        let options = if new { options.write(true).create(true).truncate(true) } else { options.append(true) };
        self.file = options.open(self.at(path)).ok();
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

fn installed(text: &str) -> Option<Installed> {
    let [id, name, version] = text.split(' ').collect::<Vec<_>>().try_into().ok()?;
    let mut icon = vec![".".repeat(32); 32];
    icon[0] = format!("{}#", ".".repeat(31));
    Some(Installed { id: id.into(), name: name.into(), version: version.into(), icon, has_texts: id == "notes" })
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
    fn replace_place(&mut self, pages: &str, part: &str, file: &str) -> bool {
        self.changes(file);
        let _ = fs::remove_file(self.at(pages));
        fs::rename(self.at(part), self.at(file)).is_ok()
    }
    fn remove_file(&mut self, path: &str) -> bool {
        self.changes(path);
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
