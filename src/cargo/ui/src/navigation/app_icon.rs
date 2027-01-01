use super::badge;
use crate::FOCUS;
use crate::app::App;
use crate::canvas::{Canvas, Font, Icon, Rect, Style};
use crate::tokens::{radii, sizes, spacing};

/// An app on the desktop: what it looks like and what it is called.
pub struct AppIcon<'a> {
    pub app: &'a App,
    /// Of a touch on it. Without one, something lies over it.
    pub value: Option<usize>,
    pub focus: bool,
}

impl AppIcon<'_> {
    pub const HEIGHT: i16 = Self::TILE + spacing::S + Self::NAME;
    pub const TILE: i16 = sizes::ROW;
    const NAME: i16 = sizes::ICON;

    /// In the middle of the width of `area`.
    pub fn draw(&self, canvas: &mut dyn Canvas, area: Rect) {
        let App { name, icon, .. } = self.app;
        let middle = area.x + area.width / 2;
        let tile = Rect::new(middle - Self::TILE / 2, area.y, Self::TILE, Self::TILE);
        let around = tile.inset(-spacing::XS);
        if let Some(value) = self.value {
            canvas.holdable(Rect { height: Self::HEIGHT + spacing::XS, ..around }, value);
        }
        canvas.raise(tile, radii::TILE);
        let inset = (Self::TILE - Icon::SIZE) / 2;
        canvas.image(icon, tile.x + inset, tile.y + inset);
        badge::draw(self.app.badge, canvas, tile);
        if self.focus {
            canvas.stroke(around, FOCUS, radii::TILE + spacing::XS as u8);
        }
        // The name is as wide as what shows the focus, and stands on paper of its own, since there are dots behind it.
        // That paper has no outline, and among the dots only square corners look clean.
        let style = Style::new(Font::Footnote).centered();
        let width = canvas.text_width(name, style).min(around.width);
        let height = canvas.text_height(name, style, width);
        let y = tile.bottom() + spacing::S;
        let text = Rect::new(middle - width / 2, y + (Self::NAME - height) / 2, width, height);
        canvas.clear(Rect::new(text.x - spacing::XS, y, width + 2 * spacing::XS, Self::NAME), 0);
        canvas.text(text, name, style);
    }
}
