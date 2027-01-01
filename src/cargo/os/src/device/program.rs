//! An app that did not come with Picco, while it is on the screen.

use std::ffi::c_void;
use std::sync::{Mutex, PoisonError};

use paperside_runtime::{Running, Stopped};
use paperside_sdk::System;
use paperside_ui::app::Input;
use paperside_ui::canvas::{Canvas, Rect};
use paperside_ui::layout::notice::Notice;
use paperside_ui::navigation::page::page;
use paperside_webserver::APPS;

use super::{Device, apps, files, input, string};

unsafe extern "C" {
    fn ps_create_folder(path: *const u8, length: usize) -> bool;
    fn ps_go_home();
}

/// The files of one app.
struct Folder(String);

impl System for Folder {
    fn files(&mut self) -> Vec<String> {
        files::names(&self.0)
    }
    fn read(&mut self, name: &str) -> Option<Vec<u8>> {
        files::read(&format!("{}/{name}", self.0))
    }
    fn write(&mut self, name: &str, bytes: &[u8]) -> bool {
        // SAFETY: the path lives longer than the call.
        unsafe { ps_create_folder(self.0.as_ptr(), self.0.len()) };
        files::write(&format!("{}/{name}", self.0), bytes)
    }
    fn close(&mut self) {
        // SAFETY: it only notes that the desktop comes next.
        unsafe { ps_go_home() }
    }
}

/// Input and drawing come from different tasks. Without a running app there is a screen that says so.
pub struct Program(Mutex<Option<Running<Device>>>);

impl Program {
    fn open(id: &str, action: Option<usize>) -> Self {
        apps::seen(id);
        let folder = format!("{}/{id}", APPS);
        let start = || {
            let wasm = files::read(&format!("{folder}.wasm")).ok_or_else(|| Stopped("it is gone".into()))?;
            let mut app = Running::start(&wasm, Box::new(Folder(folder.clone())))?;
            if let Some(action) = action {
                app.input(Input::Action(action))?;
            }
            Ok(app)
        };
        Self(Mutex::new(kept(start())))
    }

    /// Returns whether the screen must be drawn again.
    fn input(&self, input: Input) -> bool {
        let mut app = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let used = match app.as_mut().map(|app| app.input(input)) {
            Some(Err(stopped)) => {
                *app = kept(Err(stopped));
                return true;
            }
            Some(Ok(used)) => used,
            None => false,
        };
        if !used && input == Input::Back {
            // SAFETY: as in `close`.
            unsafe { ps_go_home() };
        }
        used
    }

    fn draw(&self, mut device: Device, screen: Rect) {
        let mut app = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(running) = app.as_mut() {
            match running.draw(Device(device.0), screen) {
                Ok(_) => return,
                Err(stopped) => *app = kept(Err(stopped)),
            }
            // What it has drawn so far is not a page.
            device.clear(screen, 0);
        }
        Notice { title: "App Stopped", text: "Open it again or update it" }.draw(&mut device, page(screen));
    }
}

fn kept(app: Result<Running<Device>, Stopped>) -> Option<Running<Device>> {
    app.inspect_err(|Stopped(why)| println!("An app has stopped: {why}")).ok()
}

/// # Safety
/// The id is a valid text.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ps_program_new(id: *const u8, length: usize, action: i32) -> *mut Program {
    Box::into_raw(Box::new(Program::open(&unsafe { string(id, length) }, action.try_into().ok())))
}

/// # Safety
/// `program` comes from [`ps_program_new`] and is not used afterwards.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ps_program_free(program: *mut Program) {
    drop(unsafe { Box::from_raw(program) });
}

/// # Safety
/// `program` comes from [`ps_program_new`] and is not freed yet.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ps_program_input(program: *const Program, kind: u8, value: usize) -> bool {
    input(kind, value).is_some_and(|input| unsafe { &*program }.input(input))
}

/// # Safety
/// As for [`ps_program_input`]; `area` is a valid rectangle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ps_program_draw(program: *const Program, host: *mut c_void, area: *const Rect) {
    unsafe { (*program).draw(Device(host), *area) }
}
