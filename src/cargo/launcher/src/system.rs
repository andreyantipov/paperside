//! The two menus of the status bar, which is the same on every screen. From the mark hangs what is done with Picco itself,
//! as the first menu of a Mac does, and from the name of the app beside it what the app says.

use paperside_ui::canvas::{Canvas, Rect};
use paperside_ui::presentation::alert::Alert;
use paperside_ui::presentation::menu::{Hanging, Item, Menu};

pub trait System {
    fn go_home(&mut self);
    fn open_settings(&mut self);
    fn sleep(&mut self);
    /// Draws it again with the question whether to turn it off.
    fn ask(&mut self);
    fn power_off(&mut self);
    fn close(&mut self);
}

/// What a touch means. The lines follow.
const CLOSE: usize = 0;
const ITEM: usize = 1;
const POWER_OFF: usize = ITEM + 4;

pub fn touch(value: usize, system: &mut dyn System) {
    match value.checked_sub(ITEM) {
        Some(0) => system.go_home(),
        Some(1) => system.open_settings(),
        Some(2) => system.sleep(),
        Some(3) => system.ask(),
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
    let items = [Item::new("Home"), Item::new("Settings"), Item::new("Sleep").apart(), Item::new("Power Off").apart()];
    Menu { items: &items, value: ITEM, close: CLOSE }.hang(canvas, screen, Hanging::MARK);
}

/// Which line of the menu of the app was touched. Nothing puts it away.
pub const fn touched(value: usize) -> Option<usize> {
    value.checked_sub(ITEM)
}

pub fn draw_app(canvas: &mut dyn Canvas, screen: Rect, items: &[Item]) {
    Menu { items, value: ITEM, close: CLOSE }.hang(canvas, screen, Hanging::NAME);
}
