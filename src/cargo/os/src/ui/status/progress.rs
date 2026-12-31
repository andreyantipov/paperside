use crate::canvas::{Canvas, Rect};
use crate::tokens::sizes::PROGRESS;
use crate::ui::LINE;

/// How much of something is done, in percent.
pub struct Progress {
    pub value: u8,
}

impl Progress {
    pub const HEIGHT: i16 = PROGRESS;

    pub fn draw(&self, canvas: &mut dyn Canvas, area: Rect) {
        let radius = (area.height / 2) as u8;
        let done = i32::from(area.width) * i32::from(self.value.min(100)) / 100;
        canvas.stroke(area, LINE, radius);
        canvas.fill(Rect { width: area.height.max(done as i16), ..area }, radius);
    }
}
