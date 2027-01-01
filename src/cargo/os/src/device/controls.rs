use std::ffi::c_void;

use super::{Device, turn};
use launcher::controls::{self, Control, Controls, Level};
use launcher::turn::Turn;
use paperside_ui::canvas::Rect;

unsafe extern "C" {
    // Both are negative if Picco has none.
    fn ps_level(level: u8) -> i32;
    fn ps_set_level(level: u8, percent: u8);
    fn ps_control(control: u8) -> i32;
    fn ps_press_control(host: *mut c_void, control: u8);
    /// So that a book is seen as it is now.
    fn ps_controls_turned(host: *mut c_void);
    fn ps_close_controls(host: *mut c_void);
}

// SAFETY of every call below: the host lives longer than what is drawn for it.
impl Controls for Device {
    fn level(&mut self, level: Level) -> Option<u8> {
        u8::try_from(unsafe { ps_level(level as u8) }).ok()
    }
    fn set_level(&mut self, level: Level, percent: u8) {
        unsafe { ps_set_level(level as u8, percent) }
    }
    fn control(&mut self, control: Control) -> Option<bool> {
        u8::try_from(unsafe { ps_control(control as u8) }).ok().map(|on| on != 0)
    }
    fn press(&mut self, control: Control) {
        unsafe { ps_press_control(self.0, control as u8) }
    }
    fn feels(&mut self) -> bool {
        turn::can_feel()
    }
    fn turn(&mut self) -> Turn {
        turn::now()
    }
    fn set_turn(&mut self, turn: Turn) {
        turn::set(turn);
        unsafe { ps_controls_turned(self.0) }
    }
    fn close(&mut self) {
        unsafe { ps_close_controls(self.0) }
    }
}

/// `along` is negative if it was not a slider.
#[unsafe(no_mangle)]
pub extern "C" fn ps_controls_touch(host: *mut c_void, value: usize, along: i32) -> bool {
    controls::touch(value, u16::try_from(along).ok(), &mut Device(host))
}

#[unsafe(no_mangle)]
pub extern "C" fn ps_controls_step(host: *mut c_void, more: bool) -> bool {
    controls::step(more, &mut Device(host))
}

/// # Safety
/// `area` is a valid rectangle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ps_controls_draw(host: *mut c_void, area: *const Rect) {
    controls::draw(&mut Device(host), unsafe { *area }, &mut Device(host));
}
