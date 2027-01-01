//! Which way up the text of a book is. Picco can be told, or finds out by itself how somebody holds it.

/// What somebody has chosen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Turn {
    Auto,
    #[default]
    Portrait,
    Landscape,
}

/// How Picco is held, in quarters of a turn clockwise. CrossPoint has the same numbers.
pub type Side = u8;
pub const UPRIGHT: Side = 0;
pub const UPSIDE_DOWN: Side = 2;
/// With the top to the left, so that the buttons are above the screen.
pub const TO_THE_LEFT: Side = 3;

/// What the sensor feels, in g. At rest it points up. The third one points out of the screen, or into it.
pub type Pull = [f32; 3];

/// A way to hold Picco that is known, which all others are measured from. Nobody has to know how the sensor is built
/// in: when somebody chooses `Auto`, the text is the right way up for them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Known {
    /// Where up was for the sensor, in degrees.
    pub angle: f32,
    pub side: Side,
    /// It looks into the screen, so it turns the other way round.
    pub mirrored: bool,
}

#[derive(Debug, Default)]
pub struct Turning {
    pub known: Option<Known>,
    last: Option<Side>,
    /// Where up was the last time, until something is known.
    angle: Option<f32>,
}

/// Below this Picco lies on a table, and everything stays as it is.
const HELD: f32 = 0.5;
/// How far from a side it counts as that side, in degrees. Between two of them nothing changes.
const NEAR: f32 = 30.0;

/// From -180 to 180.
fn wrap(angle: f32) -> f32 {
    (angle + 180.0).rem_euclid(360.0) - 180.0
}

impl Turning {
    /// With what was learned before.
    pub fn new(known: Option<Known>) -> Self {
        Self { known, ..Self::default() }
    }

    /// Returns the side that the text must turn to. It has to be the same twice: a hand that only moves is no wish.
    pub fn feel(&mut self, [x, y, z]: Pull, shown: Side) -> Option<Side> {
        if x.hypot(y) < HELD {
            (self.last, self.angle) = (None, None);
            return None;
        }
        let angle = y.atan2(x).to_degrees();
        let Some(known) = self.known else {
            let is_steady = self.angle.replace(angle).is_some_and(|last| wrap(angle - last).abs() < NEAR / 2.0);
            // Exactly upright, the sensor does not tell which way it looks.
            if is_steady && z.abs() > 0.1 {
                self.known = Some(Known { angle, side: shown, mirrored: z < 0.0 });
            }
            return None;
        };
        let turned = wrap(angle - known.angle) * if known.mirrored { -1.0 } else { 1.0 };
        let quarters = (turned / 90.0).round();
        if (turned - quarters * 90.0).abs() > NEAR {
            self.last = None;
            return None;
        }
        let side = (i32::from(known.side) + quarters as i32).rem_euclid(4) as Side;
        let is_steady = self.last.replace(side) == Some(side);
        (is_steady && side != shown && side != UPSIDE_DOWN).then_some(side)
    }
}

impl Known {
    /// As it is kept on the card.
    pub fn to_text(self) -> String {
        format!("{} {} {}", self.angle.round(), self.side, u8::from(self.mirrored))
    }

    pub fn from_text(text: &str) -> Option<Self> {
        let mut parts = text.split_whitespace();
        let mut next = || parts.next()?.parse::<f32>().ok().filter(|part| part.is_finite());
        let (angle, side, mirrored) = (next()?, next()?, next()?);
        Some(Self { angle, side: side as Side % 4, mirrored: mirrored != 0.0 })
    }
}
