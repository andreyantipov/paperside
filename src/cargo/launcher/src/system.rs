//! What hangs from the mark of Paperside in the corner of every screen: what is done with Picco itself. It is the same
//! everywhere, as the first menu of a Mac is.

use paperside_ui::canvas::{Canvas, Rect};
use paperside_ui::presentation::{alert::Alert, menu::Menu};

pub trait System {
    fn open_settings(&mut self);
    fn sleep(&mut self);
    /// Draws it again with the question whether to turn it off.
    fn ask(&mut self);
    fn power_off(&mut self);
    fn close(&mut self);
}

const ITEMS: [&str; 3] = ["Settings", "Sleep", "Power Off"];

/// What a touch means. The lines follow.
const CLOSE: usize = 0;
const ITEM: usize = 1;
const POWER_OFF: usize = ITEM + ITEMS.len();

pub fn touch(value: usize, system: &mut dyn System) {
    match value.checked_sub(ITEM) {
        Some(0) => system.open_settings(),
        Some(1) => system.sleep(),
        Some(2) => system.ask(),
        _ if value == POWER_OFF => system.power_off(),
        _ => system.close(),
    }
}

pub fn draw(canvas: &mut dyn Canvas, screen: Rect, asks: bool) {
    if asks {
        let (title, text) = ("Power off?", "Hold its button to start it again");
        // Nothing else is of interest now.
        canvas.pattern(screen);
        return Alert { title, text, action: ("Power Off", POWER_OFF), cancel: CLOSE }.draw(canvas, screen);
    }
    // Without these two Picco is ready at once, so they stand apart.
    Menu { items: &ITEMS, apart: Some(1), value: ITEM, close: CLOSE }.hang(canvas, screen);
}
