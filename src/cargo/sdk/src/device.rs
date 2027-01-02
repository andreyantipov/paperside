//! The functions of the system, as `src/cargo/runtime` gives them to an app.

use paperside_ui::canvas::{Canvas, Icon, Picture, Rect, Style};
use paperside_ui::presentation::menu::Item;
use paperside_ui::wire::menu_to_wire;

use crate::System;

// A text is the place of its bytes in the memory of the app and their number. The system checks both.
#[link(wasm_import_module = "paperside1")]
unsafe extern "C" {
    safe fn text(x: i32, y: i32, width: i32, height: i32, text: *const u8, length: usize, style: i32);
    safe fn text_height(text: *const u8, length: usize, style: i32, width: i32) -> i32;
    safe fn text_width(text: *const u8, length: usize, style: i32) -> i32;
    safe fn stroke(x: i32, y: i32, width: i32, height: i32, line: i32, radius: i32);
    safe fn fill(x: i32, y: i32, width: i32, height: i32, radius: i32);
    safe fn clear(x: i32, y: i32, width: i32, height: i32, radius: i32);
    safe fn pattern(x: i32, y: i32, width: i32, height: i32);
    safe fn icon(icon: i32, x: i32, y: i32, white: i32);
    safe fn picture(rows: *const u32, x: i32, y: i32, white: i32);
    safe fn code(x: i32, y: i32, width: i32, height: i32, text: *const u8, length: usize);
    safe fn touchable(x: i32, y: i32, width: i32, height: i32, value: i32);
    safe fn holdable(x: i32, y: i32, width: i32, height: i32, value: i32);
    safe fn menu(text: *const u8, length: usize);
    safe fn slidable(x: i32, y: i32, width: i32, height: i32, value: i32);
    /// These two return the number of bytes, or -1, and write as many as there is room for.
    safe fn files(to: *mut u8, room: usize) -> i32;
    safe fn read(name: *const u8, length: usize, to: *mut u8, room: usize) -> i32;
    safe fn write(name: *const u8, length: usize, bytes: *const u8, count: usize) -> i32;
    safe fn remove(name: *const u8, length: usize) -> i32;
    safe fn ask(title: *const u8, length: usize, text: *const u8, count: usize);
    /// As `files` and `read`.
    safe fn typed(to: *mut u8, room: usize) -> i32;
    safe fn now(to: *mut u8, room: usize) -> i32;
    safe fn close();
}

pub struct Device;

impl Canvas for Device {
    fn text(&mut self, area: Rect, value: &str, style: Style) {
        let Rect { x, y, width, height } = area;
        text(x.into(), y.into(), width.into(), height.into(), value.as_ptr(), value.len(), style.to_wire());
    }
    fn text_height(&mut self, text: &str, style: Style, width: i16) -> i16 {
        text_height(text.as_ptr(), text.len(), style.to_wire(), width.into()) as i16
    }
    fn text_width(&mut self, text: &str, style: Style) -> i16 {
        text_width(text.as_ptr(), text.len(), style.to_wire()) as i16
    }
    fn stroke(&mut self, area: Rect, line: u8, radius: u8) {
        let Rect { x, y, width, height } = area;
        stroke(x.into(), y.into(), width.into(), height.into(), line.into(), radius.into());
    }
    fn fill(&mut self, area: Rect, radius: u8) {
        fill(area.x.into(), area.y.into(), area.width.into(), area.height.into(), radius.into());
    }
    fn clear(&mut self, area: Rect, radius: u8) {
        clear(area.x.into(), area.y.into(), area.width.into(), area.height.into(), radius.into());
    }
    fn pattern(&mut self, area: Rect) {
        pattern(area.x.into(), area.y.into(), area.width.into(), area.height.into());
    }
    fn icon(&mut self, sign: Icon, x: i16, y: i16, white: bool) {
        icon(sign as i32, x.into(), y.into(), white.into());
    }
    fn picture(&mut self, rows: &Picture, x: i16, y: i16, white: bool) {
        picture(rows.as_ptr(), x.into(), y.into(), white.into());
    }
    /// The covers belong to the books of the system.
    fn cover(&mut self, _: usize, _: &str, _: Rect) -> bool {
        false
    }
    fn code(&mut self, area: Rect, text: &str) {
        let Rect { x, y, width, height } = area;
        code(x.into(), y.into(), width.into(), height.into(), text.as_ptr(), text.len());
    }
    fn touchable(&mut self, area: Rect, value: usize) {
        touchable(area.x.into(), area.y.into(), area.width.into(), area.height.into(), value as i32);
    }
    fn holdable(&mut self, area: Rect, value: usize) {
        holdable(area.x.into(), area.y.into(), area.width.into(), area.height.into(), value as i32);
    }
    fn menu(&mut self, items: &[Item]) {
        let text = menu_to_wire(items);
        menu(text.as_ptr(), text.len());
    }
    fn slidable(&mut self, area: Rect, value: usize) {
        slidable(area.x.into(), area.y.into(), area.width.into(), area.height.into(), value as i32);
    }
}

/// Asks for the size first, and then for the bytes.
fn take(ask: impl Fn(*mut u8, usize) -> i32) -> Option<Vec<u8>> {
    let mut bytes = vec![0; usize::try_from(ask(std::ptr::null_mut(), 0)).ok()?];
    let length = usize::try_from(ask(bytes.as_mut_ptr(), bytes.len())).ok()?;
    bytes.truncate(length);
    Some(bytes)
}

impl System for Device {
    fn files(&mut self) -> Vec<String> {
        let names = take(|to, room| files(to, room)).unwrap_or_default();
        String::from_utf8_lossy(&names).lines().map(String::from).collect()
    }
    fn read(&mut self, name: &str) -> Option<Vec<u8>> {
        take(|to, room| read(name.as_ptr(), name.len(), to, room))
    }
    fn write(&mut self, name: &str, bytes: &[u8]) -> bool {
        write(name.as_ptr(), name.len(), bytes.as_ptr(), bytes.len()) != 0
    }
    fn remove(&mut self, name: &str) -> bool {
        remove(name.as_ptr(), name.len()) != 0
    }
    fn ask(&mut self, title: &str, text: &str) {
        ask(title.as_ptr(), title.len(), text.as_ptr(), text.len());
    }
    fn typed(&mut self) -> Option<String> {
        take(|to, room| typed(to, room)).map(|text| String::from_utf8_lossy(&text).into_owned())
    }
    fn now(&mut self) -> Option<String> {
        take(|to, room| now(to, room)).map(|text| String::from_utf8_lossy(&text).into_owned())
    }
    fn close(&mut self) {
        close();
    }
}
