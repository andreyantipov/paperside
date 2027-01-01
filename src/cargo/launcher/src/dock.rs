//! The apps of Picco, which come up from the bottom over any other app.

use paperside_ui::app::App;
use paperside_ui::canvas::{Canvas, Icon, Rect};
use paperside_ui::navigation::{dock::Dock, page::page};
use paperside_ui::tokens::spacing;

pub trait Launcher {
    /// Its place in the list of apps.
    fn open_app(&mut self, app: usize);
    /// Puts the dock away.
    fn close(&mut self);
}

/// What a touch means. The apps follow.
const CLOSE: usize = 0;
const APP: usize = 1;

pub fn touch(value: usize, launcher: &mut dyn Launcher) {
    match value.checked_sub(APP) {
        Some(app) => launcher.open_app(app),
        None => launcher.close(),
    }
}

/// `open` is the app that is under it.
pub fn draw(canvas: &mut dyn Canvas, screen: Rect, apps: &[App], open: usize) {
    let inside = page(screen);
    let area = Rect { y: inside.bottom() - Dock::HEIGHT, height: Dock::HEIGHT, ..inside };
    // It floats over the page, without a line that it would cut in half below it. A touch above it puts it away.
    let top = area.y - spacing::S;
    canvas.clear(Rect { y: top, height: screen.bottom() - top, ..screen }, 0);
    canvas.touchable(Rect { height: area.y - 2 * spacing::S - inside.y, ..inside }, CLOSE);
    let icons: Vec<Icon> = apps.iter().take(Dock::MOST).map(|app| app.icon).collect();
    Dock { icons: &icons, open, value: APP }.draw(canvas, area);
}
