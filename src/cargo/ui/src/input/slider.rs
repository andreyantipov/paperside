use crate::canvas::{Canvas, Font, Rect, Style};
use crate::status::progress::Progress;
use crate::tokens::{sizes, spacing};

/// A value in percent that a finger moves.
pub struct Slider<'a> {
    pub title: &'a str,
    pub percent: u8,
    /// Of a touch on it.
    pub value: usize,
}

impl Slider<'_> {
    pub const HEIGHT: i16 = sizes::ICON + sizes::TOUCH;
    const KNOB: i16 = sizes::ICON;
    /// Room for "100%".
    const DETAIL: i16 = sizes::TOUCH;

    pub fn draw(&self, canvas: &mut dyn Canvas, area: Rect) {
        let body = Style::new(Font::Body);
        let detail = Rect { x: area.right() - Self::DETAIL, width: Self::DETAIL, ..area };
        let title = Rect { width: detail.x - spacing::S - area.x, ..area };
        let percent = format!("{}%", self.percent);
        for (place, words, style) in [(title, self.title, body), (detail, percent.as_str(), body.at_end())] {
            canvas.paragraph(place.x, place.y, place.width, words, style);
        }
        let touch = Rect { y: area.bottom() - sizes::TOUCH, height: sizes::TOUCH, ..area };
        canvas.slidable(touch, self.value);
        let middle = touch.y + touch.height / 2;
        let way = i32::from(area.width - Self::KNOB) * i32::from(self.percent.min(100)) / 100;
        let knob = Rect::new(area.x + way as i16, middle - Self::KNOB / 2, Self::KNOB, Self::KNOB);
        let track = Rect { y: middle - Progress::HEIGHT / 2, height: Progress::HEIGHT, ..area };
        Progress { value: self.percent }.draw(canvas, track);
        canvas.fill(knob, (Self::KNOB / 2) as u8);
    }
}
