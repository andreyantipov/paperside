//! All apps of Picco: those that come with it, and those on the card.

use std::ffi::c_void;
use std::sync::{LazyLock, Mutex, PoisonError};

use books_app::library::Reader;
use launcher::desktop::Launcher;
use paperside_runtime::manifest::Manifest;
use paperside_ui::app::{App, Badge};
use paperside_webserver::APPS;
use sync_app::screen::{Device as _, Link};

use super::{Device, clock, files, string};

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
/// The same for the desktop, one line for each cell. It is empty where there is no app.
const CELLS: &str = "/.paperside/desktop";

/// The order of `BuiltIn`.
pub const BOOKS: usize = 0;
pub const SYNC: usize = 1;
pub const SETTINGS: usize = 2;

/// Those that came with Picco, in this order. No app from elsewhere can have one of their names.
static BUILT_IN: LazyLock<Vec<Manifest>> = LazyLock::new(|| {
    let packages = [books_app::PACKAGE, sync_app::PACKAGE, settings_app::PACKAGE];
    packages.iter().filter_map(|package| Manifest::of_package(package, env!("CARGO_PKG_VERSION"))).collect()
});
/// So many of them are in the dock until somebody changes it.
const DOCKED: usize = 2;

fn built_in(id: &str) -> Option<usize> {
    BUILT_IN.iter().position(|app| app.id == id)
}

/// The book that somebody left for the desktop or for sleep, and comes back to.
const OPEN: &str = "/.paperside/open";

fn open_book() -> Option<String> {
    let path = String::from_utf8(files::read(OPEN)?).ok()?;
    files::is_there(&path).then_some(path)
}

/// No text if the book was closed.
///
/// # Safety
/// The path is valid for reads of that many bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ps_keep_open(path: *const u8, length: usize) {
    let path = unsafe { string(path, length) };
    if path.is_empty() {
        files::remove(OPEN);
    } else {
        files::write(OPEN, path.as_bytes());
    }
}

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
    Manifest::of(&files::read(path)?).filter(|manifest| built_in(&manifest.id).is_none())
}

pub fn id_of(path: &str) -> Option<String> {
    manifest(path).map(|manifest| manifest.id)
}

/// What the status bar says while an app that came with Picco is open.
pub fn name_of(built_in: usize) -> &'static str {
    BUILT_IN.get(built_in).map_or("", |app| &app.name)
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

fn ids(path: &str) -> Option<Vec<String>> {
    Some(String::from_utf8_lossy(&files::read(path)?).lines().map(String::from).collect())
}

// SAFETY of every call below: the host lives longer than what is drawn for it, and the id longer than the call.
impl Launcher for Device {
    fn apps(&mut self) -> Vec<App> {
        let mut apps: Vec<App> = BUILT_IN.iter().map(Manifest::app).collect();
        let [books, sync, ..] = &mut *apps else { return apps };
        // A touch goes back to the open book, so the other way is here.
        if open_book().is_some() {
            books.actions.push("Library".into());
        } else if self.latest_book().is_some() {
            books.actions.push("Continue".into());
        }
        let off = self.link() == Link::Off;
        sync.badge = if off { Badge::Off } else { Badge::None };
        sync.actions.push(if off { "Resume" } else { "Pause" }.into());
        let today = clock::today();
        let installed = manifests().into_iter().map(|manifest| {
            let count = new_files(&manifest.id).len();
            let badge = if count == 0 { Badge::None } else { Badge::Count(count.try_into().unwrap_or(u16::MAX)) };
            App { badge, today: today.filter(|_| manifest.shows_today), ..manifest.app() }
        });
        apps.extend(installed);
        apps
    }
    fn dock(&mut self) -> Vec<String> {
        ids(DOCK).unwrap_or_else(|| BUILT_IN.iter().take(DOCKED).map(|app| app.id.clone()).collect())
    }
    fn set_dock(&mut self, ids: &[String]) {
        files::write(DOCK, ids.join("\n").as_bytes());
    }
    fn cells(&mut self) -> Vec<String> {
        ids(CELLS).unwrap_or_default()
    }
    fn set_cells(&mut self, ids: &[String]) {
        files::write(CELLS, ids.join("\n").as_bytes());
    }
    fn open_app(&mut self, id: &str) {
        if let Some(book) = open_book().filter(|_| id == "books") {
            // If it does not open, the next touch shows the library.
            files::remove(OPEN);
            return self.open_book(&book);
        }
        match built_in(id) {
            Some(app) => unsafe { ps_open_app(app) },
            None => unsafe { ps_open_program(self.0, id.as_ptr(), id.len(), -1) },
        }
    }
    fn act(&mut self, id: &str, action: usize) {
        match id {
            "books" => {
                if open_book().is_some() {
                    files::remove(OPEN);
                    self.open_app(id);
                } else if let Some(book) = self.latest_book() {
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
