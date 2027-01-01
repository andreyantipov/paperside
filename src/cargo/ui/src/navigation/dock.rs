use super::app_icon::{AppIcon, draw_face};
use super::page::page;
use crate::app::App;
use crate::canvas::{Canvas, Rect};
use crate::tokens::{radii, spacing};
use crate::{FOCUS, LINE};

/// The apps that are always at hand, as at the bottom of a phone. It is as wide as they need.
pub struct Dock<'a> {
    /// From one to `MOST`.
    pub apps: &'a [App],
    /// The value of a touch on the first icon. The others follow. Without one, something lies over it.
    pub value: Option<usize>,
    /// The icon that the buttons are on.
    pub focus: Option<usize>,
}

impl Dock<'_> {
    /// As many as there are next to each other on the desktop.
    pub const MOST: usize = AppIcon::COLUMNS;
    /// Around each icon there is as much room on all sides.
    pub const HEIGHT: i16 = AppIcon::TILE + 2 * spacing::S;

    /// Where the icon with this number is. They stand as far apart as those on the desktop, so an even number of them
    /// is in line with those. What is around them reaches into the margin, as on a phone.
    pub fn tile(&self, at: usize, screen: Rect) -> Rect {
        let area = page(screen);
        let step = AppIcon::step(area.width);
        let width = step * (self.apps.len() as i16 - 1) + AppIcon::TILE;
        let x = area.x + (area.width - width) / 2 + at as i16 * step;
        Rect::new(x, area.bottom() - AppIcon::TILE, AppIcon::TILE, AppIcon::TILE)
    }

    /// The whole of it.
    pub fn plate(&self, screen: Rect) -> Rect {
        let (first, last) = (self.tile(0, screen), self.tile(self.apps.len() - 1, screen));
        Rect { width: last.right() - first.x, ..first }.inset(-spacing::S)
    }

    pub fn draw(&self, canvas: &mut dyn Canvas, screen: Rect) {
        canvas.raise(self.plate(screen), radii::TILE);
        for (at, app) in self.apps.iter().enumerate() {
            let tile = self.tile(at, screen);
            if let Some(value) = self.value {
                canvas.holdable(tile.inset(-spacing::XS), value + at);
            }
            canvas.stroke(tile, if self.focus == Some(at) { FOCUS } else { LINE }, radii::TILE);
            draw_face(app, canvas, tile);
        }
    }
}
