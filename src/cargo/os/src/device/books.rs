use std::ffi::c_void;

use books_app::library::{Book, Library, Reader, View};
use paperside_ui::canvas::Rect;
use paperside_ui::navigation::window::show;

use super::{Device, Out, apps, input, string, text, webserver};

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
    fn ps_latest_book(each: EachBook, context: *mut c_void);
    fn ps_count_books() -> usize;
    /// Negative if it is not there.
    fn ps_row_of_book(path: *const u8, length: usize) -> i32;
    fn ps_library_books(row: usize, each: EachBook, context: *mut c_void);
    fn ps_check_library() -> bool;
    fn ps_progress(path: *const u8, length: usize) -> i32;
    fn ps_find_cover(path: *const u8, length: usize, height: i32, out: Out, context: *mut c_void) -> bool;
    fn ps_make_cover(path: *const u8, length: usize, height: i32, out: Out, context: *mut c_void) -> bool;
    fn ps_is_list() -> bool;
    fn ps_set_list(is_list: bool);
    fn ps_open_book(path: *const u8, length: usize);
    fn ps_connect_phone();
    fn ps_close_books();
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
        let book = Book::new(string(path, path_length), string(title, title_length), string(author, author_length));
        (*context.cast::<&mut dyn FnMut(Book) -> bool>())(book)
    }
}

// SAFETY of every call below: pointers come from live values and are used only during the call,
// and the host lives longer than its library.
impl Reader for Device {
    fn latest_book(&mut self) -> Option<Book> {
        let mut latest = None;
        let mut visit: &mut dyn FnMut(Book) -> bool = &mut |book| {
            latest = Some(book);
            false
        };
        unsafe { ps_latest_book(each, (&raw mut visit).cast()) }
        latest
    }
    fn count_books(&mut self) -> usize {
        unsafe { ps_count_books() }
    }
    fn row_of(&mut self, path: &str) -> Option<usize> {
        usize::try_from(unsafe { ps_row_of_book(path.as_ptr(), path.len()) }).ok()
    }
    fn library_books(&mut self, row: usize, mut visit: &mut dyn FnMut(Book) -> bool) {
        unsafe { ps_library_books(row, each, (&raw mut visit).cast()) }
    }
    fn check_library(&mut self) -> bool {
        unsafe { ps_check_library() }
    }
    fn progress(&mut self, path: &str) -> Option<u8> {
        u8::try_from(unsafe { ps_progress(path.as_ptr(), path.len()) }).ok()
    }
    fn find_cover(&mut self, path: &str, height: i16) -> Option<String> {
        let (found, cover) =
            text(|out, context| unsafe { ps_find_cover(path.as_ptr(), path.len(), height.into(), out, context) });
        found.then_some(cover)
    }
    fn make_cover(&mut self, path: &str, height: i16) -> Option<String> {
        let (made, cover) =
            text(|out, context| unsafe { ps_make_cover(path.as_ptr(), path.len(), height.into(), out, context) });
        made.then_some(cover)
    }
    fn view(&mut self) -> View {
        if unsafe { ps_is_list() } { View::List } else { View::Covers }
    }
    fn set_view(&mut self, view: View) {
        unsafe { ps_set_list(view == View::List) }
    }
    fn start_over(&mut self, path: &str) {
        paperside_webserver::start_over(path, &mut webserver::Device);
    }
    fn delete_book(&mut self, path: &str) {
        paperside_webserver::delete_book(path, &mut webserver::Device);
    }
    fn open_book(&mut self, path: &str) {
        unsafe { ps_open_book(path.as_ptr(), path.len()) }
    }
    fn connect_phone(&mut self) {
        unsafe { ps_connect_phone() }
    }
    fn close(&mut self) {
        unsafe { ps_close_books() }
    }
}

/// `host` goes back to the C side with every call that draws.
#[unsafe(no_mangle)]
pub extern "C" fn ps_books_new(host: *mut c_void) -> *mut Library {
    Box::into_raw(Box::new(Library::new(&mut Device(host))))
}

/// # Safety
/// `books` comes from [`ps_books_new`] and is not used afterwards.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ps_books_free(books: *mut Library) {
    drop(unsafe { Box::from_raw(books) });
}

/// # Safety
/// `books` comes from [`ps_books_new`] and is not freed yet.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ps_books_input(books: *const Library, host: *mut c_void, kind: u8, value: usize) -> bool {
    input(kind, value).is_some_and(|input| unsafe { &*books }.input(input, &mut Device(host)))
}

/// # Safety
/// As for [`ps_books_input`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ps_books_idle(books: *const Library, host: *mut c_void) -> bool {
    unsafe { &*books }.idle(&mut Device(host))
}

/// # Safety
/// As for [`ps_books_input`]; `area` is a valid rectangle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ps_books_draw(books: *const Library, host: *mut c_void, area: *const Rect) {
    let mut device = Device(host);
    device.name(apps::name_of(apps::BOOKS));
    unsafe { show(&*books, &mut device, *area) }
}
