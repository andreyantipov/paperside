use launcher::turn::{Known, Pull, Side, TO_THE_LEFT, Turning, UPRIGHT, UPSIDE_DOWN};

/// A sensor that is built in somehow, and looks out of the screen or into it.
#[derive(Clone, Copy)]
struct Sensor {
    angle: f32,
    mirrored: bool,
}

impl Sensor {
    /// What it feels when Picco is turned clockwise by so many degrees, and leans back a little.
    fn pull(self, turned: f32) -> Pull {
        let up = (self.angle + if self.mirrored { -turned } else { turned }).to_radians();
        let z = if self.mirrored { -0.5 } else { 0.5 };
        [0.86 * up.cos(), 0.86 * up.sin(), z]
    }
}

fn sensors() -> impl Iterator<Item = Sensor> {
    (0..8).map(|at| Sensor { angle: (at / 2 * 90) as f32, mirrored: at % 2 == 1 })
}

/// Holds it until something happens, or nothing does.
fn hold(turning: &mut Turning, pull: Pull, shown: Side) -> Option<Side> {
    (0..4).find_map(|_| turning.feel(pull, shown))
}

#[test]
fn the_text_follows_however_the_sensor_is_built_in() {
    for sensor in sensors() {
        for chosen_on in [UPRIGHT, 1, TO_THE_LEFT] {
            let mut turning = Turning::default();
            assert_eq!(hold(&mut turning, sensor.pull(f32::from(chosen_on) * 90.0), chosen_on), None);
            let mut shown = chosen_on;
            for side in [UPRIGHT, 1, UPRIGHT, TO_THE_LEFT, UPRIGHT] {
                shown = hold(&mut turning, sensor.pull(f32::from(side) * 90.0 + 12.0), shown).unwrap_or(shown);
                assert_eq!(shown, side);
            }
        }
    }
}

#[test]
fn it_stays_when_nobody_means_it() {
    let sensor = Sensor { angle: 90.0, mirrored: false };
    let mut turning = Turning::default();
    // On a table there is nothing to learn from.
    assert_eq!(hold(&mut turning, [0.1, 0.1, 1.0], UPRIGHT), None);
    assert_eq!(turning.known, None);
    hold(&mut turning, sensor.pull(0.0), UPRIGHT);
    for (what, pull) in [
        ("on a table", [0.1, 0.1, 1.0]),
        ("between two sides", sensor.pull(45.0)),
        ("upside down", sensor.pull(f32::from(UPSIDE_DOWN) * 90.0)),
    ] {
        assert_eq!(hold(&mut turning, pull, UPRIGHT), None, "{what}");
    }
    assert_eq!(turning.feel(sensor.pull(90.0), UPRIGHT), None, "only for a moment");
    assert_eq!(turning.feel(sensor.pull(0.0), UPRIGHT), None);
}

#[test]
fn the_moment_of_the_choice_is_enough() {
    for sensor in sensors() {
        // Held askew and leaned back a lot, and turned before anything else is felt.
        for askew in [-20.0, 0.0, 20.0] {
            let known = Known::learn(sensor.pull(askew), UPRIGHT);
            let mut turning = Turning::new(Some(known.unwrap()));
            assert_eq!(hold(&mut turning, sensor.pull(f32::from(TO_THE_LEFT) * 90.0), UPRIGHT), Some(TO_THE_LEFT));
            assert_eq!(hold(&mut turning, sensor.pull(90.0), UPRIGHT), Some(1));
        }
        assert_eq!(Known::learn(sensor.pull(45.0), UPRIGHT), None, "it could be either side");
    }
    assert_eq!(Known::learn([0.1, 0.1, 1.0], UPRIGHT), None, "on a table");
}

#[test]
fn what_it_learned_is_kept() {
    let known = Known { angle: -90.0, side: TO_THE_LEFT, mirrored: true };
    assert_eq!(Known::from_text(&known.to_text()), Some(known));
    for broken in ["", "1", "1 2", "a b c", "NaN 0 0"] {
        assert_eq!(Known::from_text(broken), None, "{broken}");
    }
}
