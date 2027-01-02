use crate::canvas::{Canvas, Font, Rect, Style};
use crate::tokens::{sizes, spacing};

/// What is below it, in a word or two, and how much of that there is.
pub struct Heading<'a> {
    pub title: &'a str,
    /// Such as which page this is.
    pub detail: &'a str,
}

impl Heading<'_> {
    pub const HEIGHT: i16 = sizes::ICON_M;

    pub fn draw(&self, canvas: &mut dyn Canvas, area: Rect) {
        let style = Style::new(Font::Footnote);
        let detail = if self.detail.is_empty() { 0 } else { canvas.text_width(self.detail, style) + spacing::XS };
        let title = Rect { width: area.width - detail - if detail > 0 { spacing::S } else { 0 }, ..area };
        let end = Rect { x: area.right() - detail, width: detail, ..area };
        for (place, words, style) in [(title, self.title, style.bold()), (end, self.detail, style.at_end())] {
            if !words.is_empty() {
                let height = canvas.text_height(words, style, place.width);
                canvas.text(Rect { y: place.y + (Self::HEIGHT - height) / 2, height, ..place }, words, style);
            }
        }
    }
}
