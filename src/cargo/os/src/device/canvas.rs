use std::ffi::c_void;

use super::Device;
use paperside_ui::canvas::{Canvas, Icon, Picture, Rect, Style};
use paperside_ui::presentation::menu::Item;
use paperside_ui::wire::menu_to_wire;

unsafe extern "C" {
    fn ps_draw_text(host: *mut c_void, area: *const Rect, text: *const u8, length: usize, style: *const Style);
    fn ps_text_height(host: *mut c_void, text: *const u8, length: usize, style: *const Style, width: i32) -> i32;
    fn ps_text_width(host: *mut c_void, text: *const u8, length: usize, style: *const Style) -> i32;
    fn ps_pattern(host: *mut c_void, area: *const Rect);
    fn ps_stroke(host: *mut c_void, area: *const Rect, line: u8, radius: u8);
    fn ps_fill(host: *mut c_void, area: *const Rect, radius: u8);
    fn ps_clear(host: *mut c_void, area: *const Rect, radius: u8);
    fn ps_draw_icon(host: *mut c_void, icon: u8, x: i32, y: i32, white: bool);
    fn ps_draw_picture(host: *mut c_void, rows: *const u32, x: i32, y: i32, white: bool);
    fn ps_draw_cover(host: *mut c_void, slot: usize, path: *const u8, length: usize, area: *const Rect) -> bool;
    fn ps_draw_code(host: *mut c_void, area: *const Rect, text: *const u8, length: usize);
    fn ps_touchable(host: *mut c_void, area: *const Rect, value: usize);
    fn ps_holdable(host: *mut c_void, area: *const Rect, value: usize);
    fn ps_menu(text: *const u8, length: usize);
    fn ps_slidable(host: *mut c_void, area: *const Rect, value: usize);
}

// SAFETY of every call below: pointers come from live values and are used only during the call,
// and the host lives longer than its screen.
impl Canvas for Device {
    fn text(&mut self, area: Rect, text: &str, style: Style) {
        unsafe { ps_draw_text(self.0, &area, text.as_ptr(), text.len(), &style) }
    }
    fn text_height(&mut self, text: &str, style: Style, width: i16) -> i16 {
        (unsafe { ps_text_height(self.0, text.as_ptr(), text.len(), &style, width.into()) }) as i16
    }
    fn text_width(&mut self, text: &str, style: Style) -> i16 {
        (unsafe { ps_text_width(self.0, text.as_ptr(), text.len(), &style) }) as i16
    }
    fn pattern(&mut self, area: Rect) {
        unsafe { ps_pattern(self.0, &area) }
    }
    fn stroke(&mut self, area: Rect, line: u8, radius: u8) {
        unsafe { ps_stroke(self.0, &area, line, radius) }
    }
    fn fill(&mut self, area: Rect, radius: u8) {
        unsafe { ps_fill(self.0, &area, radius) }
    }
    fn clear(&mut self, area: Rect, radius: u8) {
        unsafe { ps_clear(self.0, &area, radius) }
    }
    fn icon(&mut self, icon: Icon, x: i16, y: i16, white: bool) {
        unsafe { ps_draw_icon(self.0, icon as u8, x.into(), y.into(), white) }
    }
    fn picture(&mut self, rows: &Picture, x: i16, y: i16, white: bool) {
        unsafe { ps_draw_picture(self.0, rows.as_ptr(), x.into(), y.into(), white) }
    }
    fn cover(&mut self, slot: usize, path: &str, area: Rect) -> bool {
        unsafe { ps_draw_cover(self.0, slot, path.as_ptr(), path.len(), &area) }
    }
    fn code(&mut self, area: Rect, text: &str) {
        unsafe { ps_draw_code(self.0, &area, text.as_ptr(), text.len()) }
    }
    fn touchable(&mut self, area: Rect, value: usize) {
        unsafe { ps_touchable(self.0, &area, value) }
    }
    fn holdable(&mut self, area: Rect, value: usize) {
        unsafe { ps_holdable(self.0, &area, value) }
    }
    fn menu(&mut self, items: &[Item]) {
        let text = menu_to_wire(items);
        unsafe { ps_menu(text.as_ptr(), text.len()) }
    }
    fn slidable(&mut self, area: Rect, value: usize) {
        unsafe { ps_slidable(self.0, &area, value) }
    }
}
