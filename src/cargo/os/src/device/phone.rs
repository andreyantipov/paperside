use std::ffi::c_void;

use super::{Device, Out, text};
use crate::canvas::Rect;
use crate::phone::{Phone, Step};

unsafe extern "C" {
    /// 0 while it starts, 1 with the network of Picco, 2 if an iPhone is in it, 3 in another network, 4 with Bluetooth.
    fn ps_connection() -> u8;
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

fn step() -> Step {
    match unsafe { ps_connection() } {
        1 => Step::Join { network: read(ps_network), password: read(ps_network_password) },
        2 => Step::Open { network: None },
        3 => Step::Open { network: Some(read(ps_network)) },
        4 => Step::Bluetooth,
        _ => Step::Start,
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn ps_phone_new() -> *mut Phone {
    Box::into_raw(Box::new(Phone::new(step())))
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
    unsafe { &*phone }.update(step())
}

/// # Safety
/// As for [`ps_phone_idle`]; `area` is a valid rectangle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ps_phone_draw(phone: *const Phone, host: *mut c_void, area: *const Rect) {
    unsafe { (*phone).draw(&mut Device(host), *area) }
}
