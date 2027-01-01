use crate::canvas::{Canvas, Font, Rect, Style};
use crate::tokens::{radii, sizes, spacing};
use crate::{FOCUS, LINE};

/// One of a few words, next to each other. The chosen one has a thick line.
pub struct Choice<'a> {
    pub words: &'a [&'a str],
    pub chosen: usize,
    /// Of a touch on the first one. The others follow.
    pub value: usize,
}

impl Choice<'_> {
    pub const HEIGHT: i16 = sizes::TOUCH;

    pub fn draw(&self, canvas: &mut dyn Canvas, area: Rect) {
        let style = Style::new(Font::Footnote).centered();
        for (at, place) in area.columns(self.words.len() as i16, spacing::S).enumerate() {
            canvas.touchable(place, self.value + at);
            let is_chosen = at == self.chosen;
            canvas.stroke(place, if is_chosen { FOCUS } else { LINE }, radii::TILE);
            let style = if is_chosen { style.bold() } else { style };
            let height = canvas.text_height(self.words[at], style, place.width);
            canvas.text(Rect { y: place.y + (place.height - height) / 2, height, ..place }, self.words[at], style);
        }
    }
}
