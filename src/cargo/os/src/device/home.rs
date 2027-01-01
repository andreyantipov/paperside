use std::ffi::c_void;

use super::{Device, Out, string, text};
use crate::canvas::Rect;
use crate::home::{Book, Home, Input, Place, Reader, Sync};

type EachBook = extern "C" fn(
    context: *mut c_void,
    path: *const u8,
    path_length: usize,
    title: *const u8,
    title_length: usize,
    author: *const u8,
    author_length: usize,
) -> bool;

unsafe extern "C" {
    fn ps_recent_books(each: EachBook, context: *mut c_void);
    fn ps_library_books(each: EachBook, context: *mut c_void);
    fn ps_progress(path: *const u8, length: usize) -> i32;
    fn ps_find_cover(path: *const u8, length: usize, height: i32, out: Out, context: *mut c_void) -> bool;
    fn ps_make_cover(
        host: *mut c_void,
        slot: usize,
        path: *const u8,
        length: usize,
        height: i32,
        out: Out,
        context: *mut c_void,
    ) -> bool;
    /// 0 while it is off, 1 while it is on, 2 with a phone.
    fn ps_sync() -> u8;
    fn ps_set_sync(on: bool);
    fn ps_open_book(path: *const u8, length: usize);
    fn ps_open_place(place: u8);
}

extern "C" fn each(
    context: *mut c_void,
    path: *const u8,
    path_length: usize,
    title: *const u8,
    title_length: usize,
    author: *const u8,
    author_length: usize,
) -> bool {
    // SAFETY: the context is the closure passed with this function, and the texts live for this call.
    unsafe {
        let book = Book {
            path: string(path, path_length),
            title: string(title, title_length),
            author: string(author, author_length),
        };
        (*context.cast::<&mut dyn FnMut(Book) -> bool>())(book)
    }
}

// SAFETY of every call below: pointers come from live values and are used only during the call,
// and the host lives longer than its home screen.
impl Reader for Device {
    fn recent_books(&mut self, mut visit: &mut dyn FnMut(Book) -> bool) {
        unsafe { ps_recent_books(each, (&raw mut visit).cast()) }
    }
    fn library_books(&mut self, mut visit: &mut dyn FnMut(Book) -> bool) {
        unsafe { ps_library_books(each, (&raw mut visit).cast()) }
    }
    fn progress(&mut self, path: &str) -> Option<u8> {
        u8::try_from(unsafe { ps_progress(path.as_ptr(), path.len()) }).ok()
    }
    fn find_cover(&mut self, path: &str, height: i16) -> Option<String> {
        let (found, cover) =
            text(|out, context| unsafe { ps_find_cover(path.as_ptr(), path.len(), height.into(), out, context) });
        found.then_some(cover)
    }
    fn make_cover(&mut self, slot: usize, path: &str, height: i16) -> Option<String> {
        let (made, cover) = text(|out, context| unsafe {
            ps_make_cover(self.0, slot, path.as_ptr(), path.len(), height.into(), out, context)
        });
        made.then_some(cover)
    }
    fn sync(&mut self) -> Sync {
        match unsafe { ps_sync() } {
            0 => Sync::Off,
            1 => Sync::On,
            _ => Sync::Connected,
        }
    }
    fn set_sync(&mut self, on: bool) {
        unsafe { ps_set_sync(on) }
    }
    fn open_book(&mut self, path: &str) {
        unsafe { ps_open_book(path.as_ptr(), path.len()) }
    }
    fn open_place(&mut self, place: Place) {
        unsafe { ps_open_place(place as u8) }
    }
}

/// `host` goes back to the C side with every call that draws.
#[unsafe(no_mangle)]
pub extern "C" fn ps_home_new(host: *mut c_void) -> *mut Home {
    Box::into_raw(Box::new(Home::new(&mut Device(host))))
}

/// # Safety
/// `home` comes from [`ps_home_new`] and is not used afterwards.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ps_home_free(home: *mut Home) {
    drop(unsafe { Box::from_raw(home) });
}

/// # Safety
/// `home` comes from [`ps_home_new`] and is not freed yet.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ps_home_input(home: *const Home, host: *mut c_void, kind: u8, value: usize) -> bool {
    let input = match kind {
        0 => Input::Tap(value),
        1 => Input::Next,
        2 => Input::Previous,
        3 => Input::Confirm,
        _ => Input::Back,
    };
    unsafe { &*home }.input(input, &mut Device(host))
}

/// # Safety
/// As for [`ps_home_input`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ps_home_idle(home: *const Home, host: *mut c_void) -> bool {
    unsafe { &*home }.idle(&mut Device(host))
}

/// # Safety
/// As for [`ps_home_input`]; `area` is a valid rectangle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ps_home_draw(home: *const Home, host: *mut c_void, area: *const Rect) {
    unsafe { (*home).draw(&mut Device(host), *area) }
}
