use std::ffi::c_void;

use launcher::desktop::Desktop;
use paperside_ui::canvas::Rect;

use super::{Device, apps::APPS, input};

#[unsafe(no_mangle)]
pub extern "C" fn ps_desktop_new() -> *mut Desktop {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(super::spike::run);
    Box::into_raw(Box::new(Desktop::new(&APPS)))
}

/// # Safety
/// `desktop` comes from [`ps_desktop_new`] and is not used afterwards.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ps_desktop_free(desktop: *mut Desktop) {
    drop(unsafe { Box::from_raw(desktop) });
}

/// # Safety
/// `desktop` comes from [`ps_desktop_new`] and is not freed yet.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ps_desktop_input(desktop: *const Desktop, host: *mut c_void, kind: u8, value: usize) -> bool {
    unsafe { &*desktop }.input(input(kind, value), &mut Device(host))
}

/// # Safety
/// As for [`ps_desktop_input`]; `area` is a valid rectangle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ps_desktop_draw(desktop: *const Desktop, host: *mut c_void, area: *const Rect) {
    unsafe { (*desktop).draw(&mut Device(host), *area) }
}
