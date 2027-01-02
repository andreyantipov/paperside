use crate::canvas::{Canvas, Rect};

/// Says which one of several it is.
pub struct Tick;

impl Tick {
    pub const WIDTH: i16 = 20;
    pub const HEIGHT: i16 = 16;
    const DOWN: i16 = 6;
    const LINE: i16 = 3;

    pub fn draw(&self, canvas: &mut dyn Canvas, x: i16, y: i16) {
        // Down to the right, and then up, a step of a pixel at a time.
        for at in 0..=Self::WIDTH - Self::LINE {
            let from_low = if at < Self::DOWN { Self::DOWN - at } else { at - Self::DOWN };
            let top = y + Self::HEIGHT - Self::LINE - from_low;
            canvas.fill(Rect::new(x + at, top, Self::LINE, Self::LINE), 0);
        }
    }
}
