use crate::canvas::{Canvas, Font, Rect, Style};
use crate::tokens::{sizes, spacing};
use crate::ui::input::button::Button;

/// A value that goes up and down.
pub struct Stepper<'a> {
    pub title: &'a str,
    /// What it is now.
    pub text: &'a str,
    /// Of a touch on less. The one on more follows.
    pub value: usize,
}

impl Stepper<'_> {
    const TEXT: i16 = 2 * sizes::ICON_L;

    pub fn draw(&self, canvas: &mut dyn Canvas, area: Rect) {
        let style = Style::new(Font::Body);
        let side = area.height;
        let more = Rect::new(area.right() - side, area.y, side, side);
        let text = Rect::new(more.x - spacing::S - Self::TEXT, area.y, Self::TEXT, side);
        let less = Rect::new(text.x - spacing::S - side, area.y, side, side);
        Button { title: "−", value: self.value }.draw(canvas, less);
        Button { title: "+", value: self.value + 1 }.draw(canvas, more);
        let title = Rect { width: less.x - spacing::S - area.x, ..area };
        for (place, words, style) in [(title, self.title, style), (text, self.text, style.centered())] {
            let height = canvas.text_height(words, style, place.width);
            canvas.text(Rect { y: place.y + (side - height) / 2, height, ..place }, words, style);
        }
    }
}
