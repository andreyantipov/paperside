use std::ffi::c_void;

use super::{Device, Out, apps, collect, string, text};
use books_app::reader::{Book, Cover, Entry, Layout, Place, Reader, Scene, Setting, Start, State};
use paperside_ui::canvas::{Canvas, Rect};

/// Stands for no number on the C side.
const NONE: i64 = -1;

#[repr(C)]
#[derive(Default)]
struct RawLayout {
    /// 0 while nobody makes the other pages, 1 while somebody does, 2 when all are there.
    state: u8,
    pages: u32,
    total: u32,
}

#[repr(C)]
pub struct RawScene {
    /// 0 is a page, 1 the end of the book, 2 a chapter that cannot be shown.
    kind: u8,
    percent: u8,
    page: u32,
    total: u32,
}

/// What the device must know between the calls.
#[repr(C)]
pub struct RawState {
    /// What lies over the page: 0 is nothing, 1 is something over a part of it, 2 over everything.
    cover: u8,
    ended: bool,
    busy: bool,
}

unsafe extern "C" {
    fn ps_leave_book(host: *mut c_void);
    fn ps_book_title(host: *mut c_void, out: Out, context: *mut c_void) -> bool;
    fn ps_book_chapters(host: *mut c_void) -> usize;
    fn ps_book_first_chapter(host: *mut c_void) -> usize;
    fn ps_book_saved(host: *mut c_void, out: Out, context: *mut c_void) -> bool;
    fn ps_book_save(host: *mut c_void, chapter: usize, page: usize, pages: usize, text: i64) -> bool;
    fn ps_book_progress(host: *mut c_void, chapter: usize, read: f32) -> f32;
    fn ps_book_open(host: *mut c_void, chapter: usize) -> bool;
    fn ps_book_close(host: *mut c_void);
    fn ps_book_discard(host: *mut c_void);
    fn ps_book_layout(host: *mut c_void, layout: *mut RawLayout);
    fn ps_book_begin(host: *mut c_void) -> bool;
    fn ps_book_build(host: *mut c_void, pages: usize) -> bool;
    fn ps_book_text_before(host: *mut c_void, page: usize) -> i64;
    fn ps_book_page_with(host: *mut c_void, text: u32) -> i64;
    fn ps_book_page_of(host: *mut c_void, anchor: *const u8, length: usize) -> i64;
    fn ps_book_load(host: *mut c_void, page: usize) -> bool;
    fn ps_book_resolve(host: *mut c_void, link: *const u8, length: usize) -> i64;
    fn ps_book_count_entries(host: *mut c_void) -> usize;
    fn ps_book_entry(
        host: *mut c_void,
        at: usize,
        level: *mut u8,
        anchor: Out,
        anchor_context: *mut c_void,
        title: Out,
        title_context: *mut c_void,
    ) -> i64;
    fn ps_book_entry_of(host: *mut c_void, chapter: usize, page: usize) -> i64;
    fn ps_book_setting(host: *mut c_void, setting: u8) -> u16;
    fn ps_book_change(host: *mut c_void, setting: u8, more: bool) -> bool;
}

fn number(value: i64) -> Option<usize> {
    usize::try_from(value).ok()
}

// SAFETY of every call below: pointers come from live values and are used only during the call,
// and the host lives longer than its reader.
impl Book for Device {
    fn leave(&mut self) {
        unsafe { ps_leave_book(self.0) }
    }
    fn title(&mut self) -> String {
        text(|out, context| unsafe { ps_book_title(self.0, out, context) }).1
    }
    fn chapters(&mut self) -> usize {
        unsafe { ps_book_chapters(self.0) }
    }
    fn start(&mut self) -> Start {
        let (is_there, bytes) = collect(|out, context| unsafe { ps_book_saved(self.0, out, context) });
        let first = unsafe { ps_book_first_chapter(self.0) };
        Start::from_bytes(is_there.then_some(&bytes), first)
    }
    fn save(&mut self, place: &Place) -> bool {
        let Place { chapter, page, pages, text } = *place;
        unsafe { ps_book_save(self.0, chapter, page, pages, text.map_or(NONE, i64::from)) }
    }
    fn progress(&mut self, chapter: usize, read: f32) -> f32 {
        unsafe { ps_book_progress(self.0, chapter, read) }
    }
    fn open(&mut self, chapter: usize) -> bool {
        unsafe { ps_book_open(self.0, chapter) }
    }
    fn close(&mut self) {
        unsafe { ps_book_close(self.0) }
    }
    fn discard(&mut self) {
        unsafe { ps_book_discard(self.0) }
    }
    fn layout(&mut self) -> Layout {
        let mut layout = RawLayout::default();
        unsafe { ps_book_layout(self.0, &raw mut layout) };
        let state = match layout.state {
            0 => State::Waiting,
            1 => State::Building,
            _ => State::Done,
        };
        Layout { state, pages: layout.pages as usize, total: layout.total as usize }
    }
    fn begin(&mut self) -> bool {
        unsafe { ps_book_begin(self.0) }
    }
    fn build(&mut self, pages: usize) -> bool {
        unsafe { ps_book_build(self.0, pages) }
    }
    fn text_before(&mut self, page: usize) -> Option<u32> {
        u32::try_from(unsafe { ps_book_text_before(self.0, page) }).ok()
    }
    fn page_with(&mut self, text: u32) -> Option<usize> {
        number(unsafe { ps_book_page_with(self.0, text) })
    }
    fn page_of(&mut self, anchor: &str) -> Option<usize> {
        number(unsafe { ps_book_page_of(self.0, anchor.as_ptr(), anchor.len()) })
    }
    fn load(&mut self, page: usize) -> bool {
        unsafe { ps_book_load(self.0, page) }
    }
    fn resolve(&mut self, link: &str, chapter: usize) -> Option<(usize, String)> {
        let (file, anchor) = link.split_once('#').unwrap_or((link, ""));
        let chapter = if file.is_empty() {
            chapter
        } else {
            number(unsafe { ps_book_resolve(self.0, link.as_ptr(), link.len()) })?
        };
        Some((chapter, anchor.into()))
    }
    fn count_entries(&mut self) -> usize {
        unsafe { ps_book_count_entries(self.0) }
    }
    fn entry(&mut self, at: usize) -> Entry {
        let mut level = 0;
        let mut title = String::new();
        let mut chapter = NONE;
        let (_, anchor) = text(|anchor, anchor_context| {
            title = text(|out, context| {
                chapter = unsafe { ps_book_entry(self.0, at, &raw mut level, anchor, anchor_context, out, context) };
                true
            })
            .1;
            true
        });
        Entry { title, level, chapter: number(chapter).unwrap_or(usize::MAX), anchor }
    }
    fn entry_of(&mut self, chapter: usize, page: usize) -> Option<usize> {
        number(unsafe { ps_book_entry_of(self.0, chapter, page) })
    }
    fn setting(&mut self, setting: Setting) -> u16 {
        unsafe { ps_book_setting(self.0, setting as u8) }
    }
    fn change(&mut self, setting: Setting, more: bool) -> bool {
        unsafe { ps_book_change(self.0, setting as u8, more) }
    }
}

/// `host` goes back to the C side with every call. The host calls one function at a time.
#[unsafe(no_mangle)]
pub extern "C" fn ps_reader_new(host: *mut c_void) -> *mut Reader {
    Box::into_raw(Box::new(Reader::new(&mut Device(host))))
}

/// # Safety
/// `reader` comes from [`ps_reader_new`] and is not used afterwards.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ps_reader_free(reader: *mut Reader) {
    drop(unsafe { Box::from_raw(reader) });
}

/// # Safety
/// `reader` comes from [`ps_reader_new`] and is not freed yet; `state` can be written.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ps_reader_state(reader: *const Reader, host: *mut c_void, state: *mut RawState) {
    let reader = unsafe { &*reader };
    let cover = match reader.cover() {
        Cover::Nothing => 0,
        Cover::Part => 1,
        Cover::Everything => 2,
    };
    unsafe { *state = RawState { cover, ended: reader.is_at_end(), busy: reader.is_busy(&mut Device(host)) } }
}

/// Returns whether the screen must be drawn again.
///
/// # Safety
/// As for [`ps_reader_state`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ps_reader_input(reader: *mut Reader, host: *mut c_void, kind: u8, value: usize) -> bool {
    let (reader, book) = (unsafe { &mut *reader }, &mut Device(host));
    match kind {
        0 => return reader.turn(value != 0, book),
        1 => return reader.skip(value != 0, book),
        2 => return reader.return_from_end(),
        3 => return reader.idle(book),
        4 => return reader.choose(value, book),
        5 => reader.close_panel(),
        6 => return reader.turn_panel(value != 0, book),
        7 => return reader.press(value, book),
        _ => reader.lay_out_again(book),
    }
    true
}

/// # Safety
/// As for [`ps_reader_state`]; the link has this length.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ps_reader_follow(
    reader: *mut Reader,
    host: *mut c_void,
    link: *const u8,
    length: usize,
) -> bool {
    unsafe { (*reader).follow(&string(link, length), &mut Device(host)) }
}

/// # Safety
/// As for [`ps_reader_state`]; `scene` can be written.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ps_reader_prepare(reader: *mut Reader, host: *mut c_void, scene: *mut RawScene) {
    let next = match unsafe { &mut *reader }.prepare(&mut Device(host)) {
        Scene::Page { page, total, percent } => RawScene { kind: 0, percent, page: page as u32, total: total as u32 },
        Scene::End => RawScene { kind: 1, percent: 100, page: 0, total: 0 },
        Scene::Failed => RawScene { kind: 2, percent: 0, page: 0, total: 0 },
    };
    unsafe { *scene = next }
}

/// # Safety
/// As for [`ps_reader_state`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ps_reader_keep(reader: *mut Reader, host: *mut c_void) {
    unsafe { &mut *reader }.keep(&mut Device(host));
}

/// # Safety
/// As for [`ps_reader_state`]; `area` is a valid rectangle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ps_reader_draw(reader: *mut Reader, host: *mut c_void, area: *const Rect) {
    unsafe { (*reader).draw(&mut Device(host), *area, &mut Device(host)) }
}

/// What the status bar says while the book is open.
///
/// # Safety
/// As for [`ps_reader_state`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ps_reader_name(reader: *const Reader, host: *mut c_void) {
    let (reader, mut device) = (unsafe { &*reader }, Device(host));
    device.name(apps::name_of(apps::BOOKS));
    device.menu(&reader.menu());
}
