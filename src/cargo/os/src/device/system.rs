use std::ffi::c_void;

use launcher::asleep::{self, Rest};
use launcher::system::{self, System};
use paperside_ui::canvas::Rect;
use paperside_ui::presentation::menu::Hanging;
use paperside_ui::wire::menu_from_wire;

use super::{Device, string};

unsafe extern "C" {
    fn ps_open_app(app: usize);
    fn ps_go_home();
    fn ps_name(name: *const u8, length: usize);
    fn ps_ask_to_rest(host: *mut c_void);
    fn ps_rest(host: *mut c_void, is_off: bool);
    fn ps_close_system(host: *mut c_void);
}

// SAFETY of every call below: the host lives longer than what is drawn for it.
impl System for Device {
    fn go_home(&mut self) {
        unsafe { ps_go_home() }
    }
    fn open_settings(&mut self) {
        const SETTINGS: usize = 2;
        unsafe { ps_open_app(SETTINGS) }
    }
    fn sleep(&mut self) {
        unsafe { ps_rest(self.0, false) }
    }
    fn ask(&mut self) {
        unsafe { ps_ask_to_rest(self.0) }
    }
    fn power_off(&mut self) {
        unsafe { ps_rest(self.0, true) }
    }
    fn close(&mut self) {
        unsafe { ps_close_system(self.0) }
    }
}

impl Device {
    /// What stands in the status bar: the name of the app whose page is drawn. Its menu comes after that.
    pub fn name(&mut self, name: &str) {
        unsafe { ps_name(name.as_ptr(), name.len()) }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn ps_mark_left() -> i16 {
    Hanging::MARK
}

#[unsafe(no_mangle)]
pub extern "C" fn ps_name_left() -> i16 {
    Hanging::NAME
}

/// Which line of the menu of an app was touched, or a negative number.
#[unsafe(no_mangle)]
pub extern "C" fn ps_menu_line(value: usize) -> i32 {
    system::touched(value).map_or(-1, |line| line as i32)
}

/// # Safety
/// `area` is a valid rectangle, and the menu is valid for reads of that many bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ps_menu_draw(host: *mut c_void, area: *const Rect, menu: *const u8, length: usize) {
    let items = menu_from_wire(&unsafe { string(menu, length) });
    system::draw_app(&mut Device(host), unsafe { *area }, &items);
}

#[unsafe(no_mangle)]
pub extern "C" fn ps_system_touch(host: *mut c_void, value: usize) {
    system::touch(value, &mut Device(host));
}

/// # Safety
/// `area` is a valid rectangle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ps_system_draw(host: *mut c_void, area: *const Rect, asks: bool) {
    system::draw(&mut Device(host), unsafe { *area }, asks);
}

#[unsafe(no_mangle)]
pub extern "C" fn ps_asleep_height() -> i16 {
    asleep::HEIGHT
}

/// `kind` is `Kind` in `bridge/util/Rest.cpp`.
///
/// # Safety
/// `band` is a valid rectangle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ps_asleep_draw(host: *mut c_void, band: *const Rect, kind: u8, percent: u8) {
    let rest = match kind {
        0 => Rest::Charging(percent),
        1 => Rest::Charged,
        2 => Rest::Updating(percent),
        _ => Rest::Off,
    };
    asleep::draw(&mut Device(host), unsafe { *band }, rest);
}
