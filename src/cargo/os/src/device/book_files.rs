use std::ffi::c_void;

use paperside_webserver::BookFiles;

use super::webserver::Device;
use super::{Out, Text, text};

unsafe extern "C" {
    fn ps_is_book(path: *const u8, length: usize) -> bool;
    fn ps_cache_of(path: *const u8, length: usize, out: Out, context: *mut c_void) -> bool;
    fn ps_new_cache_of(path: *const u8, length: usize, out: Out, context: *mut c_void) -> bool;
    fn ps_bookmarks_of(path: *const u8, length: usize, out: Out, context: *mut c_void) -> bool;
    fn ps_rename_with_clippings(from: *const u8, from_length: usize, to: *const u8, to_length: usize) -> bool;
    fn ps_remove_file(path: *const u8, length: usize) -> bool;
    fn ps_forget_cache(path: *const u8, length: usize);
    fn ps_recent_book_moved(from: *const Text, to: *const Text, old_cache: *const Text, new_cache: *const Text);
    fn ps_last_book(out: Out, context: *mut c_void);
    fn ps_set_last_book(path: *const u8, length: usize);
    fn ps_sleep_image_changed(path: *const u8, length: usize);
    fn ps_library_changed();
    fn ps_replace_place(pages: *const Text, part: *const Text, file: *const Text) -> bool;
}

type Find = unsafe extern "C" fn(path: *const u8, length: usize, out: Out, context: *mut c_void) -> bool;

fn find(call: Find, path: &str) -> Option<String> {
    // SAFETY: the pointers are used only during the call.
    let (found, name) = text(|out, context| unsafe { call(path.as_ptr(), path.len(), out, context) });
    found.then_some(name)
}

// SAFETY of every call below: pointers come from live slices and are used only during the call.
impl BookFiles for Device {
    fn is_book(&mut self, path: &str) -> bool {
        unsafe { ps_is_book(path.as_ptr(), path.len()) }
    }
    fn cache_of(&mut self, path: &str) -> Option<String> {
        find(ps_cache_of, path)
    }
    fn new_cache_of(&mut self, path: &str) -> Option<String> {
        find(ps_new_cache_of, path)
    }
    fn bookmarks_of(&mut self, path: &str) -> Option<String> {
        find(ps_bookmarks_of, path)
    }
    fn rename_with_clippings(&mut self, from: &str, to: &str) -> bool {
        unsafe { ps_rename_with_clippings(from.as_ptr(), from.len(), to.as_ptr(), to.len()) }
    }
    fn remove_file(&mut self, path: &str) -> bool {
        unsafe { ps_remove_file(path.as_ptr(), path.len()) }
    }
    fn forget_cache(&mut self, path: &str) {
        unsafe { ps_forget_cache(path.as_ptr(), path.len()) }
    }
    fn recent_book_moved(&mut self, from: &str, to: &str, old_cache: &str, new_cache: &str) {
        unsafe { ps_recent_book_moved(&from.into(), &to.into(), &old_cache.into(), &new_cache.into()) }
    }
    fn last_book(&mut self) -> String {
        text(|out, context| {
            unsafe { ps_last_book(out, context) };
            true
        })
        .1
    }
    fn set_last_book(&mut self, path: &str) {
        unsafe { ps_set_last_book(path.as_ptr(), path.len()) }
    }
    fn sleep_image_changed(&mut self, path: &str) {
        unsafe { ps_sleep_image_changed(path.as_ptr(), path.len()) }
    }
    fn library_changed(&mut self) {
        unsafe { ps_library_changed() }
    }
    fn replace_place(&mut self, pages: &str, part: &str, file: &str) -> bool {
        unsafe { ps_replace_place(&pages.into(), &part.into(), &file.into()) }
    }
}
