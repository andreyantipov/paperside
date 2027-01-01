//! Small files on the card, each read and written as a whole. It is for the main loop; the server has its own.

use std::ffi::c_void;

use super::{Out, collect, string};

type Each =
    extern "C" fn(context: *mut c_void, name: *const u8, length: usize, size: u64, folder: bool, hidden: bool) -> bool;

unsafe extern "C" {
    fn ps_list(path: *const u8, length: usize, each: Each, context: *mut c_void) -> bool;
    fn ps_read_file(path: *const u8, length: usize, out: Out, context: *mut c_void) -> bool;
    fn ps_file_exists(path: *const u8, length: usize) -> bool;
    fn ps_remove_file(path: *const u8, length: usize) -> bool;
    fn ps_write_file(path: *const u8, length: usize, bytes: *const u8, count: usize) -> bool;
}

extern "C" fn each(
    context: *mut c_void,
    name: *const u8,
    length: usize,
    _: u64,
    is_folder: bool,
    is_hidden: bool,
) -> bool {
    if !is_folder && !is_hidden {
        // SAFETY: the context is the list passed with this function, and the name lives for this call.
        unsafe { (*context.cast::<Vec<String>>()).push(string(name, length)) }
    }
    true
}

// SAFETY of every call below: pointers come from live values and are used only during the call.

/// The names of what is in a folder, in order.
pub fn names(folder: &str) -> Vec<String> {
    let mut names = Vec::new();
    unsafe { ps_list(folder.as_ptr(), folder.len(), each, (&raw mut names).cast()) };
    // What was not written to the end.
    names.retain(|name: &String| !name.ends_with(".part"));
    names.sort();
    names
}

pub fn read(path: &str) -> Option<Vec<u8>> {
    let (found, bytes) = collect(|out, context| unsafe { ps_read_file(path.as_ptr(), path.len(), out, context) });
    found.then_some(bytes)
}

pub fn is_there(path: &str) -> bool {
    unsafe { ps_file_exists(path.as_ptr(), path.len()) }
}

pub fn remove(path: &str) -> bool {
    unsafe { ps_remove_file(path.as_ptr(), path.len()) }
}

/// What was there stays if this does not work.
pub fn write(path: &str, bytes: &[u8]) -> bool {
    unsafe { ps_write_file(path.as_ptr(), path.len(), bytes.as_ptr(), bytes.len()) }
}
