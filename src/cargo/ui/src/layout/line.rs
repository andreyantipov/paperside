use crate::LINE;
use crate::canvas::{Canvas, Rect};

/// Parts what is above it from what is below.
pub struct Line;

impl Line {
    pub const HEIGHT: i16 = LINE as i16;

    pub fn draw(&self, canvas: &mut dyn Canvas, area: Rect) {
        canvas.fill(Rect { height: Self::HEIGHT, ..area }, 0);
    }
}
