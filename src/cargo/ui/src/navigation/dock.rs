use super::badge;
use crate::app::App;
use crate::canvas::{Canvas, Icon, Rect};
use crate::tokens::{radii, sizes, spacing};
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
    /// More do not fit on an upright screen.
    pub const MOST: usize = 5;
    /// Around each icon there is as much room on all sides.
    pub const HEIGHT: i16 = Self::TILE + 2 * spacing::S;
    const TILE: i16 = sizes::FIELD;

    /// In the middle of `area`.
    fn plate(&self, area: Rect) -> Rect {
        let width = Self::HEIGHT * self.apps.len() as i16;
        Rect { x: area.x + (area.width - width) / 2, width, ..area }
    }

    /// Where the icon with this number is.
    pub fn tile(&self, at: usize, area: Rect) -> Rect {
        let plate = self.plate(area);
        Rect { x: plate.x + at as i16 * Self::HEIGHT, width: Self::HEIGHT, ..plate }.inset(spacing::S)
    }

    pub fn draw(&self, canvas: &mut dyn Canvas, area: Rect) {
        canvas.raise(self.plate(area), radii::TILE);
        for (at, app) in self.apps.iter().enumerate() {
            let tile = self.tile(at, area);
            if let Some(value) = self.value {
                canvas.holdable(tile.inset(-spacing::XS), value + at);
            }
            canvas.stroke(tile, if self.focus == Some(at) { FOCUS } else { LINE }, radii::TILE);
            let inset = (Self::TILE - Icon::SIZE) / 2;
            canvas.image(&app.icon, tile.x + inset, tile.y + inset);
            badge::draw(app.badge, canvas, tile);
        }
    }
}
