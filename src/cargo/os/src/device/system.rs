use std::ffi::c_void;

use launcher::asleep::{self, Rest};
use launcher::system::{self, System};
use paperside_ui::canvas::Rect;

use super::Device;

unsafe extern "C" {
    fn ps_open_app(app: usize);
    fn ps_ask_to_rest(host: *mut c_void);
    fn ps_rest(host: *mut c_void, is_off: bool);
    fn ps_close_system(host: *mut c_void);
}

// SAFETY of every call below: the host lives longer than what is drawn for it.
impl System for Device {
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
