use crate::canvas::{Canvas, Font, Rect, Style};
use crate::input::button::Button;
use crate::navigation::page::page;
use crate::tokens::{radii, sizes, spacing};

/// Asks before something that is hard to take back. It stands in the middle, so the finger that asked for it is not on
/// the answer already.
pub struct Alert<'a> {
    pub title: &'a str,
    pub text: &'a str,
    /// What happens with a yes, and the value of a touch on it.
    pub action: (&'a str, usize),
    pub cancel: usize,
}

impl Alert<'_> {
    pub fn draw(&self, canvas: &mut dyn Canvas, screen: Rect) {
        let inside = page(screen);
        let width = inside.width.min(7 * sizes::TOUCH);
        let words = width - 2 * spacing::L;
        let texts = [
            (self.title, Style::new(Font::Title).bold().centered().lines(2), spacing::XS),
            (self.text, Style::new(Font::Body).centered().lines(3), spacing::L),
        ];
        let mut height = 2 * spacing::L + sizes::TOUCH;
        for (text, style, gap) in texts {
            height += canvas.text_height(text, style, words) + gap;
        }
        let x = inside.x + (inside.width - width) / 2;
        let plate = Rect::new(x, inside.y + (inside.height - height) / 2, width, height);
        canvas.lift();
        canvas.raise(plate, radii::TILE);
        let mut y = plate.y + spacing::L;
        for (text, style, gap) in texts {
            y = canvas.paragraph(plate.x + spacing::L, y, words, text, style) + gap;
        }
        let row = Rect::new(plate.x + spacing::L, y, words, sizes::TOUCH);
        for (place, (title, value)) in row.columns(2, spacing::M).zip([("Cancel", self.cancel), self.action]) {
            Button { title, value }.draw(canvas, place);
        }
    }
}
