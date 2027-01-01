//! A folder in the memory of a computer, for the tests of an app. Every copy of it is the same folder, so a test keeps
//! one and gives the other away.

use std::cell::{RefCell, RefMut};
use std::collections::BTreeMap;
use std::rc::Rc;

use crate::System;

#[derive(Default)]
pub struct Kept {
    pub files: BTreeMap<String, Vec<u8>>,
    /// What stands above the keyboard, and the text that is in it already.
    pub asked: Option<(String, String)>,
    pub typed: Option<String>,
    pub now: Option<String>,
    pub closed: bool,
}

#[derive(Clone, Default)]
pub struct Folder(Rc<RefCell<Kept>>);

impl Folder {
    pub fn of<'a>(files: impl IntoIterator<Item = (&'a str, &'a str)>) -> Self {
        let folder = Self::default();
        folder.kept().files = files.into_iter().map(|(name, text)| (name.into(), text.into())).collect();
        folder
    }

    pub fn kept(&self) -> RefMut<'_, Kept> {
        self.0.borrow_mut()
    }

    /// Nothing if it is not there.
    pub fn text(&self, name: &str) -> Option<String> {
        self.kept().files.get(name).map(|text| String::from_utf8_lossy(text).into_owned())
    }
}

impl System for Folder {
    fn files(&mut self) -> Vec<String> {
        self.kept().files.keys().cloned().collect()
    }
    fn read(&mut self, name: &str) -> Option<Vec<u8>> {
        self.kept().files.get(name).cloned()
    }
    fn write(&mut self, name: &str, bytes: &[u8]) -> bool {
        self.kept().files.insert(name.into(), bytes.into());
        true
    }
    fn remove(&mut self, name: &str) -> bool {
        self.kept().files.remove(name).is_some()
    }
    fn ask(&mut self, title: &str, text: &str) {
        self.kept().asked = Some((title.into(), text.into()));
    }
    fn typed(&mut self) -> Option<String> {
        self.kept().typed.take()
    }
    fn now(&mut self) -> Option<String> {
        self.kept().now.clone()
    }
    fn close(&mut self) {
        self.kept().closed = true;
    }
}
