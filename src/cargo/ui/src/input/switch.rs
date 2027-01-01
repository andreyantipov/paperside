use crate::canvas::{Canvas, Font, Rect, Style};
use crate::tokens::{sizes, spacing};

/// Something that is on or off, with its name before it. All of the line can be touched.
pub struct Switch<'a> {
    pub title: &'a str,
    pub on: bool,
    /// Of a touch on it.
    pub value: usize,
}

impl Switch<'_> {
    const EDGE: u8 = 2;
    const HEIGHT: i16 = sizes::ICON_L;
    const WIDTH: i16 = sizes::ROW;

    pub fn draw(&self, canvas: &mut dyn Canvas, area: Rect) {
        canvas.touchable(area, self.value);
        let middle = |height: i16| area.y + (area.height - height) / 2;
        let track = Rect::new(area.right() - Self::WIDTH, middle(Self::HEIGHT), Self::WIDTH, Self::HEIGHT);
        let round = (Self::HEIGHT / 2) as u8;
        let knob = Self::HEIGHT - 2 * spacing::XS;
        let place = Rect::new(track.x + spacing::XS, track.y + spacing::XS, knob, knob);
        if self.on {
            canvas.fill(track, round);
            canvas.clear(Rect { x: track.right() - spacing::XS - knob, ..place }, (knob / 2) as u8);
        } else {
            canvas.stroke(track, Self::EDGE, round);
            canvas.stroke(place, Self::EDGE, (knob / 2) as u8);
        }
        let style = Style::new(Font::Body);
        let width = track.x - spacing::S - area.x;
        let height = canvas.text_height(self.title, style, width);
        canvas.text(Rect::new(area.x, middle(height), width, height), self.title, style);
    }
}
