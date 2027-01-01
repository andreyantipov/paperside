use std::ffi::c_void;

use super::{Device, Out, text};
use crate::canvas::Rect;
use crate::phone::{Network, Phone};

unsafe extern "C" {
    /// Whether its own network is there.
    fn ps_is_open() -> bool;
    fn ps_network(out: Out, context: *mut c_void);
    fn ps_network_password(out: Out, context: *mut c_void);
}

fn read(call: unsafe extern "C" fn(Out, *mut c_void)) -> String {
    text(|out, context| {
        // SAFETY: the context is used only during the call.
        unsafe { call(out, context) };
        true
    })
    .1
}

fn network() -> Option<Network> {
    unsafe { ps_is_open() }.then(|| Network { name: read(ps_network), password: read(ps_network_password) })
}

#[unsafe(no_mangle)]
pub extern "C" fn ps_phone_new() -> *mut Phone {
    Box::into_raw(Box::new(Phone::new(network())))
}

/// # Safety
/// `phone` comes from [`ps_phone_new`] and is not used afterwards.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ps_phone_free(phone: *mut Phone) {
    drop(unsafe { Box::from_raw(phone) });
}

/// # Safety
/// `phone` comes from [`ps_phone_new`] and is not freed yet.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ps_phone_idle(phone: *const Phone) -> bool {
    unsafe { &*phone }.update(network())
}

/// # Safety
/// As for [`ps_phone_idle`]; `area` is a valid rectangle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ps_phone_draw(phone: *const Phone, host: *mut c_void, area: *const Rect) {
    unsafe { (*phone).draw(&mut Device(host), *area) }
}
