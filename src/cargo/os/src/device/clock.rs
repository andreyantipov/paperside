//! What time it is. Picco learns it from the phone, so it needs no internet for that.

use std::ffi::c_void;

use paperside_ui::date::Date;

use super::{Out, text};

unsafe extern "C" {
    /// Such as `20270131-203000`. `false` if the clock was never set.
    fn ps_clock(out: Out, context: *mut c_void) -> bool;
    fn ps_set_clock(seconds: i64, offset: i32, later: i32);
}

pub fn now() -> Option<String> {
    // SAFETY: the context is used only during the call.
    let (known, now) = text(|out, context| unsafe { ps_clock(out, context) });
    known.then_some(now)
}

pub fn today() -> Option<Date> {
    Date::parse(&now()?)
}

/// `offset` is how many minutes the phone is before UTC, and `later` the same in half a year.
pub fn set(seconds: i64, offset: i32, later: i32) {
    // SAFETY: it only takes numbers.
    unsafe { ps_set_clock(seconds, offset, later) }
}

/// The day, such as 20270131, or 0. Whoever shows it can see whether it has changed.
#[unsafe(no_mangle)]
pub extern "C" fn ps_today() -> u32 {
    today().map_or(0, |date| (u32::from(date.year) * 100 + u32::from(date.month)) * 100 + u32::from(date.day))
}
