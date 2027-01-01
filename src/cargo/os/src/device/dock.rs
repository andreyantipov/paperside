use std::ffi::c_void;

use super::{Device, apps::APPS};
use launcher::dock::{self, Launcher};
use paperside_ui::canvas::Rect;

unsafe extern "C" {
    fn ps_open_app(app: usize);
    fn ps_close_dock(host: *mut c_void);
}

// SAFETY of every call below: the host lives longer than what is drawn for it.
impl Launcher for Device {
    fn open_app(&mut self, app: usize) {
        unsafe { ps_open_app(app) }
    }
    fn close(&mut self) {
        unsafe { ps_close_dock(self.0) }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn ps_dock_touch(host: *mut c_void, value: usize) {
    dock::touch(value, &mut Device(host));
}

/// # Safety
/// `area` is a valid rectangle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ps_dock_draw(host: *mut c_void, area: *const Rect, open: u8) {
    dock::draw(&mut Device(host), unsafe { *area }, &APPS, open.into());
}
