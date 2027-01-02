use super::app_icon::{AppIcon, draw_face};
use super::page::page;
use crate::app::App;
use crate::canvas::{Canvas, Rect};
use crate::tokens::{radii, spacing};
use crate::{FOCUS, LINE};

/// The apps that are always at hand, as at the bottom of a phone. It is as wide as they need: there is as much room
/// between two icons as around all of them.
pub struct Dock<'a> {
    /// From one to `MOST`.
    pub apps: &'a [App],
    /// The value of a touch on the first icon. The others follow. Without one, something lies over it.
    pub value: Option<usize>,
    /// The icon that the buttons are on, or the finger.
    pub focus: Option<usize>,
}

impl Dock<'_> {
    /// As many as there are next to each other on the desktop.
    pub const MOST: usize = AppIcon::COLUMNS;
    pub const HEIGHT: i16 = AppIcon::TILE + 2 * AppIcon::GAP;

    /// Where the icon with this number is among so many. A full dock is in line with the columns of the desktop.
    pub fn tile(at: usize, count: usize, screen: Rect) -> Rect {
        let area = page(screen);
        let x = AppIcon::left(count, screen) + at as i16 * AppIcon::STEP;
        Rect::new(x, area.bottom() - AppIcon::GAP - AppIcon::TILE, AppIcon::TILE, AppIcon::TILE)
    }

    /// The whole of it.
    pub fn plate(count: usize, screen: Rect) -> Rect {
        let (first, last) = (Self::tile(0, count, screen), Self::tile(count - 1, count, screen));
        Rect { width: last.right() - first.x, ..first }.inset(-AppIcon::GAP)
    }

    /// The place among so many that is the closest to this one.
    pub fn nearest(x: i16, count: usize, screen: Rect) -> usize {
        let left = Self::tile(0, count, screen).x - AppIcon::GAP / 2;
        usize::try_from((x - left) / AppIcon::STEP).unwrap_or(0).min(count - 1)
    }

    pub fn draw(&self, canvas: &mut dyn Canvas, screen: Rect) {
        let count = self.apps.len();
        let plate = Self::plate(count, screen);
        // It lies flat, so that what stands out are the icons, which look as they do on the desktop.
        const ROUND: u8 = radii::TILE + AppIcon::GAP as u8;
        canvas.clear(plate, ROUND);
        canvas.stroke(plate, 2 * LINE, ROUND);
        for (at, app) in self.apps.iter().enumerate() {
            let tile = Self::tile(at, count, screen);
            let around = tile.inset(-spacing::XS);
            if let Some(value) = self.value {
                canvas.holdable(around, value + at);
            }
            canvas.raise(tile, radii::TILE);
            draw_face(app, canvas, tile);
            if self.focus == Some(at) {
                canvas.stroke(around, FOCUS, radii::TILE + spacing::XS as u8);
            }
        }
    }
}
