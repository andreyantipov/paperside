use crate::canvas::{Canvas, Font, Rect, Style};
use crate::tokens::{radii, spacing};
use crate::ui::FOCUS;

/// The one thing to do on a screen.
pub struct Button<'a> {
    pub title: &'a str,
    /// Of a touch on it.
    pub value: usize,
}

impl Button<'_> {
    pub fn draw(&self, canvas: &mut dyn Canvas, area: Rect) {
        let style = Style::new(Font::Body).bold().centered();
        let width = area.width - 2 * spacing::L;
        let height = canvas.text_height(self.title, style, width);
        canvas.touchable(area, self.value);
        canvas.stroke(area, FOCUS, radii::TILE);
        let top = area.y + (area.height - height) / 2;
        canvas.text(Rect::new(area.x + spacing::L, top, width, height), self.title, style);
    }
}
