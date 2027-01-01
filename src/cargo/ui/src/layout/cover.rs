use crate::canvas::{Canvas, Font, Rect, Style};
use crate::tokens::spacing;
use crate::{FOCUS, LINE};

/// The cover of a book, or its title until there is one.
pub struct Cover<'a> {
    pub title: &'a str,
    pub image: Option<&'a str>,
    /// Its place in the cache of images.
    pub slot: usize,
    pub focus: bool,
}

impl Cover<'_> {
    pub const fn width(height: i16) -> i16 {
        height * 2 / 3
    }

    pub fn draw(&self, canvas: &mut dyn Canvas, area: Rect) {
        let has_image = self.image.is_some_and(|path| canvas.cover(self.slot, path, area));
        if !has_image && !self.title.is_empty() {
            let style = Style::new(Font::Footnote).centered().lines(5);
            let inside = area.inset(spacing::S);
            let height = canvas.text_height(self.title, style, inside.width).min(inside.height);
            let y = inside.y + (inside.height - height) / 2;
            canvas.text(Rect::new(inside.x, y, inside.width, height), self.title, style);
        }
        canvas.stroke(area, LINE, 0);
        if self.focus {
            canvas.stroke(area.inset(-spacing::XS), FOCUS, spacing::XS as u8);
        }
    }
}
