use crate::canvas::{Canvas, Rect};
use crate::tokens::spacing;
use crate::ui::navigation::page::page;

/// Comes up from the bottom over what is there. A touch above it closes it.
pub struct Sheet {
    /// The value of that touch.
    pub close: usize,
}

impl Sheet {
    /// Returns the area for what is on it, which is `height` high.
    pub fn draw(&self, canvas: &mut dyn Canvas, screen: Rect, height: i16) -> Rect {
        let inside = page(screen);
        let content = Rect { y: inside.bottom() - height, height, ..inside };
        let top = content.y - spacing::L;
        canvas.sheet(Rect { y: top, height: screen.bottom() - top, ..screen });
        canvas.touchable(Rect { height: top - spacing::S - inside.y, ..inside }, self.close);
        content
    }
}
