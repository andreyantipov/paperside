use crate::FOCUS;
use crate::canvas::{Canvas, Font, Icon, Rect, Style};
use crate::tokens::{radii, spacing};

/// The one thing to do on a screen.
pub struct Button<'a> {
    pub title: &'a str,
    /// Of a touch on it.
    pub value: usize,
}

impl Button<'_> {
    pub fn draw(&self, canvas: &mut dyn Canvas, area: Rect) {
        let style = Style::new(Font::Body).bold().centered();
        let width = area.width - 2 * spacing::S;
        let height = canvas.text_height(self.title, style, width);
        canvas.touchable(area, self.value);
        canvas.stroke(area, FOCUS, radii::TILE);
        let top = area.y + (area.height - height) / 2;
        canvas.text(Rect::new(area.x + spacing::S, top, width, height), self.title, style);
    }
}

/// The same with an icon, for what needs no word.
pub struct IconButton {
    pub icon: Icon,
    /// Of a touch on it.
    pub value: usize,
}

impl IconButton {
    pub fn draw(&self, canvas: &mut dyn Canvas, area: Rect) {
        canvas.touchable(area, self.value);
        canvas.stroke(area, FOCUS, radii::TILE);
        let (x, y) = (area.x + (area.width - Icon::SIZE) / 2, area.y + (area.height - Icon::SIZE) / 2);
        canvas.icon(self.icon, x, y, false);
    }
}
