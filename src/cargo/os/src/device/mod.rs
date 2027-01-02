//! The C side of the traits, which the C++ in `bridge` implements.
//!
//! Text is UTF-8 with a length and no terminator. Pointers are used only during the call that
//! they are passed to.

mod apps;
mod book_files;
mod books;
mod canvas;
mod clock;
mod controls;
mod desktop;
mod encryption;
mod files;
mod gesture;
mod memory;
mod networks;
mod places;
mod program;
mod reader;
mod settings;
mod sync_screen;
mod system;
mod turn;
mod webserver;

use std::ffi::c_void;
use std::slice;

use paperside_ui::app::Input;

/// The `Screen` in the bridge that is being shown.
struct Device(*mut c_void);

/// `Press` in `bridge/components/Screen.h` has the same numbers as the input of an app.
fn input(kind: u8, value: usize) -> Option<Input> {
    Input::from_wire(kind.into(), value as i32)
}

/// A piece of text that both sides can keep in a list. No text is a null pointer or a length of 0.
#[repr(C)]
struct Text {
    bytes: *const u8,
    length: usize,
}

impl From<&str> for Text {
    fn from(text: &str) -> Self {
        Self { bytes: text.as_ptr(), length: text.len() }
    }
}

impl Text {
    /// # Safety
    /// The text is still there.
    unsafe fn read(&self) -> String {
        unsafe { string(self.bytes, self.length) }
    }
}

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

/// Collects what the C side writes.
fn collect(call: impl FnOnce(Out, *mut c_void) -> bool) -> (bool, Vec<u8>) {
    let mut bytes = Vec::new();
    let mut collect: &mut dyn FnMut(&[u8]) -> bool = &mut |part| {
        bytes.extend_from_slice(part);
        true
    };
    let ok = call(out, (&raw mut collect).cast());
    (ok, bytes)
}

/// Receives one text of a list after the other.
extern "C" fn add(context: *mut c_void, name: *const u8, length: usize) -> bool {
    // SAFETY: the context is the list passed with this function, and the name lives for this call.
    unsafe { (*context.cast::<Vec<String>>()).push(string(name, length)) }
    true
}

/// Of a function that always has some.
fn words(call: unsafe extern "C" fn(Out, *mut c_void)) -> String {
    text(|out, context| {
        // SAFETY: the context is used only during the call.
        unsafe { call(out, context) };
        true
    })
    .1
}

fn text(call: impl FnOnce(Out, *mut c_void) -> bool) -> (bool, String) {
    let (ok, bytes) = collect(call);
    (ok, String::from_utf8_lossy(&bytes).into_owned())
}
