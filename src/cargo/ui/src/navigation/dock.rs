use crate::LINE;
use crate::canvas::{Canvas, Icon, Rect};
use crate::tokens::{radii, sizes, spacing};

/// The icons of the apps, as at the bottom of a phone. It is as wide as they need.
pub struct Dock<'a> {
    /// From one to `MOST`.
    pub icons: &'a [Icon],
    /// The app that is on the screen.
    pub open: usize,
    /// The value of a touch on the first icon. The others follow.
    pub value: usize,
}

impl Dock<'_> {
    /// More do not fit on an upright screen.
    pub const MOST: usize = 5;
    /// Around each icon there is as much room on all sides.
    pub const HEIGHT: i16 = Self::TILE + 2 * spacing::S;
    const TILE: i16 = sizes::FIELD;

    /// In the middle of `area`.
    pub fn draw(&self, canvas: &mut dyn Canvas, area: Rect) {
        let width = Self::HEIGHT * self.icons.len() as i16;
        let plate = Rect { x: area.x + (area.width - width) / 2, width, ..area };
        canvas.raise(plate, radii::TILE);
        for (at, (icon, place)) in self.icons.iter().zip(plate.columns(self.icons.len() as i16, 0)).enumerate() {
            let tile = place.inset(spacing::S);
            canvas.touchable(tile.inset(-spacing::XS), self.value + at);
            canvas.stroke(tile, LINE, radii::TILE);
            let inset = (Self::TILE - Icon::SIZE) / 2;
            canvas.icon(*icon, tile.x + inset, tile.y + inset, false);
            if self.open == at {
                const DOT: i16 = spacing::XS;
                let dot = Rect::new(tile.x + (tile.width - DOT) / 2, tile.bottom() + (spacing::S - DOT) / 2, DOT, DOT);
                canvas.fill(dot, (DOT / 2) as u8);
            }
        }
    }
}
