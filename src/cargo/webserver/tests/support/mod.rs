//! A reader made of a folder on this computer, for the tests and for `bun run grid`.

use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::PathBuf;

use paperside_webserver::{Document, Entry, Host};

pub struct Folder {
    root: PathBuf,
    file: Option<File>,
    pub hotspot: Option<String>,
    pub documents: [String; 4],
    pub changes: Vec<(Document, String)>,
}

impl Folder {
    pub fn new(root: PathBuf) -> Self {
        let documents = [
            r#"{"version":"dev","battery":82,"network":"Home"}"#,
            r#"[{"key":"nightMode","name":"Night mode","category":"Display","type":"toggle","value":0},
                {"key":"fontSize","name":"Font size","category":"Reader","type":"enum","value":1,"options":["Small","Medium","Large"]},
                {"key":"margin","name":"Margin","category":"Reader","type":"value","value":10,"min":0,"max":40,"step":5}]"#,
            r#"[{"index":0,"ssid":"Home","hasPassword":true}]"#,
            r#"[{"index":0,"name":"Gutenberg","url":"https://m.gutenberg.org/ebooks.opds/","username":"","hasPassword":false}]"#,
        ];
        Self { root, file: None, hotspot: None, documents: documents.map(String::from), changes: Vec::new() }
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
    fn read_document(&mut self, document: Document, out: &mut dyn FnMut(&[u8]) -> bool) -> bool {
        out(self.documents[document as usize].as_bytes())
    }
    fn update_document(&mut self, document: Document, json: &[u8]) -> Result<(), String> {
        self.changes.push((document, String::from_utf8_lossy(json).into()));
        Ok(())
    }
    fn delete_from_document(&mut self, _: Document, _: &[u8]) -> Result<(), String> {
        Err("There is no such entry".into())
    }
    fn is_protected(&mut self, path: &str) -> bool {
        path.split('/').any(|name| name.starts_with('.'))
    }
    fn find(&mut self, path: &str) -> Option<Entry> {
        let data = fs::metadata(self.at(path)).ok()?;
        let name = path.rsplit('/').next()?.into();
        Some(Entry { name, size: data.len(), folder: data.is_dir() })
    }
    fn list(&mut self, folder: &str, each: &mut dyn FnMut(Entry) -> bool) -> bool {
        let Ok(items) = fs::read_dir(self.at(folder)) else { return false };
        for item in items.flatten() {
            let Ok(data) = item.metadata() else { continue };
            let name = item.file_name().to_string_lossy().into_owned();
            if !name.starts_with('.') && !each(Entry { name, size: data.len(), folder: data.is_dir() }) {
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
    fn remove(&mut self, path: &str) -> bool {
        let path = self.at(path);
        if path.is_dir() { fs::remove_dir_all(path).is_ok() } else { fs::remove_file(path).is_ok() }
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
    fn finish_upload(&mut self, part: &str, path: &str) -> bool {
        self.rename(part, path)
    }
}
