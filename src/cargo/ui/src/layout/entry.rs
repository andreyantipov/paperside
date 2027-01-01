use crate::canvas::{Canvas, Font, Rect, Style};
use crate::tokens::{sizes, spacing};

/// A line of a list with what it is, and below it a little of what is in it.
pub struct Entry<'a> {
    pub title: &'a str,
    pub detail: &'a str,
    pub focus: bool,
    /// Of a touch on it, which can be a long one.
    pub value: usize,
}

impl Entry<'_> {
    pub const HEIGHT: i16 = 12 * spacing::XS;
    /// Without a detail.
    pub const LOW: i16 = sizes::FIELD;

    pub fn draw(&self, canvas: &mut dyn Canvas, area: Rect) {
        let (title, footnote) = (Style { bold: self.focus, ..Style::new(Font::Body) }, Style::new(Font::Footnote));
        canvas.holdable(area, self.value);
        let below = if self.detail.is_empty() { 0 } else { canvas.text_height(self.detail, footnote, area.width) };
        let height = canvas.text_height(self.title, title, area.width) + below;
        let y = canvas.paragraph(area.x, area.y + (area.height - height) / 2, area.width, self.title, title);
        if below > 0 {
            canvas.paragraph(area.x, y, area.width, self.detail, footnote);
        }
    }
}
