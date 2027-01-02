use std::ffi::c_void;

use launcher::desktop::Desktop;
use paperside_ui::canvas::Rect;

use super::{Device, input};

#[unsafe(no_mangle)]
pub extern "C" fn ps_desktop_new(host: *mut c_void) -> *mut Desktop {
    Box::into_raw(Box::new(Desktop::new(&mut Device(host))))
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
    input(kind, value).is_some_and(|input| unsafe { &*desktop }.input(input, &mut Device(host)))
}

/// # Safety
/// As for [`ps_desktop_input`]; `area` is a valid rectangle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ps_desktop_draw(desktop: *const Desktop, host: *mut c_void, area: *const Rect) {
    let mut device = Device(host);
    device.name("");
    unsafe { (*desktop).draw(&mut device, *area) }
}

/// The finger that holds something is here.
///
/// # Safety
/// As for [`ps_desktop_input`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ps_desktop_drag(desktop: *const Desktop, x: i16, y: i16) -> bool {
    unsafe { &*desktop }.drag((x, y))
}

/// It has left the screen.
///
/// # Safety
/// As for [`ps_desktop_input`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ps_desktop_let_go(desktop: *const Desktop, host: *mut c_void) -> bool {
    unsafe { &*desktop }.let_go(&mut Device(host))
}
