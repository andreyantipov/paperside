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
    /// A lower one has no room for a title.
    const LEAST: i16 = 16 * spacing::XS;

    pub const fn width(height: i16) -> i16 {
        height * 2 / 3
    }

    pub fn draw(&self, canvas: &mut dyn Canvas, area: Rect) {
        let has_image = self.image.is_some_and(|path| canvas.cover(self.slot, path, area));
        if !has_image && area.height < Self::LEAST {
            // Its back, and the first letter of its name.
            let back = Rect { width: spacing::XS, ..area };
            canvas.fill(back, 0);
            let letter: String = self.title.chars().take(1).collect();
            let style = Style::new(Font::Title).bold().centered();
            let place = Rect { x: back.right(), width: area.width - back.width, ..area };
            let height = canvas.text_height(&letter, style, place.width);
            canvas.text(Rect { y: place.y + (place.height - height) / 2, height, ..place }, &letter, style);
        } else if !has_image {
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
