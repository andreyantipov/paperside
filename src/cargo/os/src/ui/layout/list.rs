use crate::canvas::{Canvas, Font, Rect, Style};
use crate::tokens::spacing;

/// How many levels are still told apart. Deeper ones would leave no room for the words.
const LEVELS: u8 = 3;

/// A line of a list that can be touched.
pub struct Row<'a> {
    pub title: &'a str,
    /// How far it is indented.
    pub level: u8,
    pub chosen: bool,
    /// Of a touch on it.
    pub value: usize,
}

impl Row<'_> {
    pub fn draw(&self, canvas: &mut dyn Canvas, area: Rect) {
        let style = Style { bold: self.chosen, ..Style::new(Font::Body).lines(2) };
        let indent = i16::from(self.level.min(LEVELS)) * spacing::L;
        let width = area.width - indent;
        canvas.touchable(area, self.value);
        let height = canvas.text_height(self.title, style, width);
        canvas.text(Rect::new(area.x + indent, area.y + (area.height - height) / 2, width, height), self.title, style);
    }
}
