//! The C side of the traits, which the C++ in `bridge` implements.
//!
//! Text is UTF-8 with a length and no terminator. Pointers are used only during the call that
//! they are passed to.

mod launcher;
mod webserver;

use std::ffi::c_void;
use std::slice;

/// Receives a piece of text; `context` is what was passed along with this function.
type Out = extern "C" fn(context: *mut c_void, bytes: *const u8, length: usize) -> bool;

/// # Safety
/// The bytes stay valid for as long as the result is used. A null pointer stands for no text.
unsafe fn bytes<'a>(bytes: *const u8, length: usize) -> &'a [u8] {
    if length == 0 { &[] } else { unsafe { slice::from_raw_parts(bytes, length) } }
}

/// # Safety
/// As for [`bytes`].
unsafe fn string(text: *const u8, length: usize) -> String {
    String::from_utf8_lossy(unsafe { bytes(text, length) }).into_owned()
}

extern "C" fn out(context: *mut c_void, text: *const u8, length: usize) -> bool {
    // SAFETY: the context is the closure passed with this function.
    unsafe { (*context.cast::<&mut dyn FnMut(&[u8]) -> bool>())(bytes(text, length)) }
}

/// Collects what the C side writes as text.
fn text(call: impl FnOnce(Out, *mut c_void) -> bool) -> (bool, String) {
    let mut bytes = Vec::new();
    let mut collect: &mut dyn FnMut(&[u8]) -> bool = &mut |part| {
        bytes.extend_from_slice(part);
        true
    };
    let ok = call(out, (&raw mut collect).cast());
    (ok, String::from_utf8_lossy(&bytes).into_owned())
}
