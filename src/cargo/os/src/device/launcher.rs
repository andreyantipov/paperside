use std::ffi::c_void;

use super::{Out, string, text};
use crate::canvas::{Canvas, Icon, Rect, Style};
use crate::launcher::{Book, Input, Launcher, Place, Reader};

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
    fn ps_open_book(path: *const u8, length: usize);
    fn ps_open_place(place: u8);

    fn ps_draw_text(host: *mut c_void, area: *const Rect, text: *const u8, length: usize, style: *const Style);
    fn ps_text_height(host: *mut c_void, text: *const u8, length: usize, style: *const Style, width: i32) -> i32;
    fn ps_stroke(host: *mut c_void, area: *const Rect, line: u8, radius: u8);
    fn ps_fill(host: *mut c_void, area: *const Rect, radius: u8);
    fn ps_draw_icon(host: *mut c_void, icon: u8, x: i32, y: i32);
    fn ps_draw_cover(host: *mut c_void, slot: usize, path: *const u8, length: usize, area: *const Rect) -> bool;
    fn ps_touchable(host: *mut c_void, area: *const Rect, value: usize);
}

/// The C++ screen that hosts the launcher.
struct Device(*mut c_void);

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
// and the host lives longer than its launcher.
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
    fn open_book(&mut self, path: &str) {
        unsafe { ps_open_book(path.as_ptr(), path.len()) }
    }
    fn open_place(&mut self, place: Place) {
        unsafe { ps_open_place(place as u8) }
    }
}

impl Canvas for Device {
    fn text(&mut self, area: Rect, text: &str, style: Style) {
        unsafe { ps_draw_text(self.0, &area, text.as_ptr(), text.len(), &style) }
    }
    fn text_height(&mut self, text: &str, style: Style, width: i16) -> i16 {
        (unsafe { ps_text_height(self.0, text.as_ptr(), text.len(), &style, width.into()) }) as i16
    }
    fn stroke(&mut self, area: Rect, line: u8, radius: u8) {
        unsafe { ps_stroke(self.0, &area, line, radius) }
    }
    fn fill(&mut self, area: Rect, radius: u8) {
        unsafe { ps_fill(self.0, &area, radius) }
    }
    fn icon(&mut self, icon: Icon, x: i16, y: i16) {
        unsafe { ps_draw_icon(self.0, icon as u8, x.into(), y.into()) }
    }
    fn cover(&mut self, slot: usize, path: &str, area: Rect) -> bool {
        unsafe { ps_draw_cover(self.0, slot, path.as_ptr(), path.len(), &area) }
    }
    fn touchable(&mut self, area: Rect, value: usize) {
        unsafe { ps_touchable(self.0, &area, value) }
    }
}

/// `host` goes back to the C side with every call that draws.
#[unsafe(no_mangle)]
pub extern "C" fn ps_launcher_new(host: *mut c_void) -> *mut Launcher {
    Box::into_raw(Box::new(Launcher::new(&mut Device(host))))
}

/// # Safety
/// `launcher` comes from [`ps_launcher_new`] and is not used afterwards.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ps_launcher_free(launcher: *mut Launcher) {
    drop(unsafe { Box::from_raw(launcher) });
}

/// # Safety
/// `launcher` comes from [`ps_launcher_new`] and is not freed yet.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ps_launcher_input(
    launcher: *const Launcher,
    host: *mut c_void,
    kind: u8,
    value: usize,
) -> bool {
    let input = match kind {
        0 => Input::Tap(value),
        1 => Input::Next,
        2 => Input::Previous,
        3 => Input::Confirm,
        _ => Input::Back,
    };
    unsafe { &*launcher }.input(input, &mut Device(host))
}

/// # Safety
/// As for [`ps_launcher_input`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ps_launcher_idle(launcher: *const Launcher, host: *mut c_void) -> bool {
    unsafe { &*launcher }.idle(&mut Device(host))
}

/// # Safety
/// As for [`ps_launcher_input`]; `area` is a valid rectangle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ps_launcher_draw(launcher: *const Launcher, host: *mut c_void, area: *const Rect) {
    unsafe { (*launcher).draw(&mut Device(host), *area) }
}
