use crate::canvas::{Canvas, Icon, Rect};
use crate::tokens::spacing;
use crate::ui::LINE;

/// Something that is on or off. It is as high as an icon, so it can take the place of one.
pub struct Switch {
    pub on: bool,
}

impl Switch {
    pub const HEIGHT: i16 = Icon::SIZE;
    pub const WIDTH: i16 = Self::HEIGHT * 7 / 4;

    pub fn draw(&self, canvas: &mut dyn Canvas, x: i16, y: i16) {
        let radius = |height: i16| (height / 2) as u8;
        let track = Rect::new(x, y, Self::WIDTH, Self::HEIGHT);
        let side = Self::HEIGHT - 2 * spacing::XS;
        let left = if self.on { track.right() - spacing::XS - side } else { x + spacing::XS };
        let knob = Rect::new(left, y + spacing::XS, side, side);
        canvas.stroke(track, LINE, radius(Self::HEIGHT));
        if self.on { canvas.fill(knob, radius(side)) } else { canvas.stroke(knob, LINE, radius(side)) }
    }
}
