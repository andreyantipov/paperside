use crate::canvas::{Canvas, Font, Rect, Style};
use crate::navigation::{dock::Dock, page::page};
use crate::tokens::{radii, spacing};

/// A few words over everything else, above the place of the dock, where they hide the least.
pub struct Message<'a>(pub &'a str);

impl Message<'_> {
    pub fn draw(&self, canvas: &mut dyn Canvas, screen: Rect) {
        let inside = page(screen);
        let style = Style::new(Font::Body);
        let (padding, most) = (spacing::L, inside.width - 2 * spacing::L);
        let width = canvas.text_width(self.0, style).min(most);
        let height = canvas.text_height(self.0, style, width);
        let plate = Rect::new(0, 0, width + 2 * padding, height + 2 * spacing::M);
        let x = inside.x + (inside.width - plate.width) / 2;
        let y = inside.bottom() - Dock::HEIGHT - spacing::L - plate.height;
        let plate = Rect { x, y, ..plate };
        canvas.lift();
        canvas.raise(plate, radii::TILE);
        canvas.text(Rect::new(x + padding, y + spacing::M, width, height), self.0, style);
    }
}
