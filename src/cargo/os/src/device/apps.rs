//! All apps of Picco: those that come with it, and those on the card.

use std::ffi::c_void;
use std::sync::{Mutex, PoisonError};

use books_app::library::Reader;
use launcher::desktop::Launcher;
use paperside_runtime::manifest::Manifest;
use paperside_ui::app::{App, Badge};
use paperside_ui::canvas::Icon;
use paperside_webserver::APPS;
use sync_app::screen::{Device as _, Link};

use super::{Device, files};

unsafe extern "C" {
    /// One that came with Picco, in the order of `BuiltIn` in `bridge/home/HomeActivity.cpp`.
    fn ps_open_app(app: usize);
    /// `action` is negative if there is none.
    fn ps_open_program(host: *mut c_void, id: *const u8, length: usize, action: i32);
}

/// In the folder of an app, the names of its files that came from a phone since it was open. No app can name it.
const NEW: &str = ".new";
/// The ids of those in the dock, one in a line.
const DOCK: &str = "/.paperside/dock";

const BUILT_IN: [&str; 3] = ["books", "sync", "settings"];

/// What was found on the card, until something changes: reading the files takes a while.
static INSTALLED: Mutex<Option<Vec<Manifest>>> = Mutex::new(None);

pub fn forget() {
    *INSTALLED.lock().unwrap_or_else(PoisonError::into_inner) = None;
}

/// Of those that did not come with Picco.
pub fn manifests() -> Vec<Manifest> {
    let mut known = INSTALLED.lock().unwrap_or_else(PoisonError::into_inner);
    let find = || {
        let of = |name: &String| {
            let manifest = manifest(&format!("{APPS}/{name}"))?;
            (*name == format!("{}.wasm", manifest.id)).then_some(manifest)
        };
        files::names(APPS).iter().filter_map(of).collect()
    };
    known.get_or_insert_with(find).clone()
}

/// Nothing if it is no app, or has the name of one that came with Picco.
fn manifest(path: &str) -> Option<Manifest> {
    Manifest::of(&files::read(path)?).filter(|manifest| !BUILT_IN.contains(&&*manifest.id))
}

pub fn id_of(path: &str) -> Option<String> {
    manifest(path).map(|manifest| manifest.id)
}

/// The names of the files that came since the app was open.
fn new_files(id: &str) -> Vec<String> {
    let names = files::read(&format!("{APPS}/{id}/{NEW}")).unwrap_or_default();
    String::from_utf8_lossy(&names).lines().map(String::from).collect()
}

pub fn note_new(id: &str, name: &str) {
    let mut names = new_files(id);
    let is_there = files::read(&format!("{APPS}/{id}/{name}")).is_some();
    names.retain(|other| other != name);
    if is_there {
        names.push(name.into());
    }
    files::write(&format!("{APPS}/{id}/{NEW}"), names.join("\n").as_bytes());
}

/// It is open now, so nothing of it is new.
pub fn seen(id: &str) {
    if !new_files(id).is_empty() {
        files::write(&format!("{APPS}/{id}/{NEW}"), &[]);
    }
}

// SAFETY of every call below: the host lives longer than what is drawn for it, and the id longer than the call.
impl Launcher for Device {
    fn apps(&mut self) -> Vec<App> {
        let mut books = books_app::APP;
        if self.latest_book().is_some() {
            books.actions.push("Continue".into());
        }
        let mut sync = sync_app::APP;
        let off = self.link() == Link::Off;
        sync.badge = if off { Badge::Off } else { Badge::None };
        sync.actions.push(if off { "Resume" } else { "Pause" }.into());
        // The settings are those of CrossPoint.
        let settings = App::built_in("settings", "Settings", Icon::Settings);
        let installed = manifests().into_iter().map(|manifest| {
            let count = new_files(&manifest.id).len();
            let badge = if count == 0 { Badge::None } else { Badge::Count(count.try_into().unwrap_or(u16::MAX)) };
            App { badge, ..manifest.app() }
        });
        [books, sync, settings].into_iter().chain(installed).collect()
    }
    fn dock(&mut self) -> Vec<String> {
        match files::read(DOCK) {
            Some(ids) => String::from_utf8_lossy(&ids).lines().map(String::from).collect(),
            None => BUILT_IN.map(String::from).into(),
        }
    }
    fn set_dock(&mut self, ids: &[String]) {
        files::write(DOCK, ids.join("\n").as_bytes());
    }
    fn open_app(&mut self, id: &str) {
        match BUILT_IN.iter().position(|built_in| *built_in == id) {
            Some(app) => unsafe { ps_open_app(app) },
            None => unsafe { ps_open_program(self.0, id.as_ptr(), id.len(), -1) },
        }
    }
    fn act(&mut self, id: &str, action: usize) {
        match id {
            "books" => {
                if let Some(book) = self.latest_book() {
                    self.open_book(&book.path);
                }
            }
            "sync" => {
                let off = self.link() == Link::Off;
                self.turn(off);
            }
            _ => unsafe { ps_open_program(self.0, id.as_ptr(), id.len(), action as i32) },
        }
    }
}
