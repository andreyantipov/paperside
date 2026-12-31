use crate::canvas::{Canvas, Font, Rect, Style};
use crate::tokens::spacing;

/// What a screen says when it has nothing to show.
pub struct Notice<'a> {
    pub title: &'a str,
    pub text: &'a str,
}

impl Notice<'_> {
    pub fn draw(&self, canvas: &mut dyn Canvas, area: Rect) {
        let title = Style::new(Font::Title).bold().centered();
        let text = Style::new(Font::Body).centered().lines(2);
        let height = canvas.text_height(self.title, title, area.width)
            + spacing::XS
            + canvas.text_height(self.text, text, area.width);
        let y = area.y + (area.height - height) / 2;
        let y = canvas.paragraph(area.x, y, area.width, self.title, title);
        canvas.paragraph(area.x, y + spacing::XS, area.width, self.text, text);
    }
}
