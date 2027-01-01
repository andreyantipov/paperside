use crate::canvas::{Canvas, Rect};
use crate::navigation::page::page;
use crate::tokens::{sizes, spacing};

/// The line between it and what is under it.
const EDGE: i16 = 2;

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
        canvas.clear(Rect { y: top, height: screen.bottom() - top, ..screen }, 0);
        canvas.fill(Rect { y: top, height: EDGE, ..screen }, 0);
        canvas.touchable(Rect { height: top - spacing::S - inside.y, ..inside }, self.close);
        content
    }

    /// The same from the top, where a touch below closes it.
    pub fn draw_from_top(&self, canvas: &mut dyn Canvas, screen: Rect, height: i16) -> Rect {
        let inside = page(screen);
        let content = Rect { height, ..inside };
        let bottom = content.bottom() + spacing::L;
        canvas.clear(Rect { height: bottom - screen.y, ..screen }, 0);
        canvas.fill(Rect { y: bottom - EDGE, height: EDGE, ..screen }, 0);
        let below = bottom + spacing::S;
        // On its side the screen can have no room left for a finger.
        let rest = Rect { y: below, height: inside.bottom() - below, ..inside };
        if rest.height >= sizes::TOUCH {
            canvas.touchable(rest, self.close);
        }
        content
    }
}
