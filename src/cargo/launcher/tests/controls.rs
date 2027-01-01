use launcher::controls::{Control, Controls, Level, draw, step, touch};
use launcher::turn::Turn;
use paperside_ui::canvas::Rect;
use paperside_ui::testing::{Page, SCREEN};

#[derive(Default)]
struct Fake {
    brightness: Option<u8>,
    warmth: Option<u8>,
    missing: Vec<Control>,
    pressed: Vec<Control>,
    turn: Turn,
    feels: bool,
    closed: bool,
}

impl Controls for Fake {
    fn level(&mut self, level: Level) -> Option<u8> {
        if level == Level::Brightness { self.brightness } else { self.warmth }
    }
    fn set_level(&mut self, level: Level, percent: u8) {
        *(if level == Level::Brightness { &mut self.brightness } else { &mut self.warmth }) = Some(percent);
    }
    fn control(&mut self, control: Control) -> Option<bool> {
        (!self.missing.contains(&control)).then(|| self.pressed.contains(&control))
    }
    fn press(&mut self, control: Control) {
        self.pressed.push(control);
    }
    fn feels(&mut self) -> bool {
        self.feels
    }
    fn turn(&mut self) -> Turn {
        self.turn
    }
    fn set_turn(&mut self, turn: Turn) {
        self.turn = turn;
    }
    fn close(&mut self) {
        self.closed = true;
    }
}

fn shown(controls: &mut Fake, screen: Rect) -> Page {
    let mut page = Page::on(screen);
    draw(&mut page, screen, controls);
    assert_eq!(page.problems(), [""; 0], "{:?}", page.texts);
    page
}

/// The value of a touch in the middle of what is there.
fn value_at(page: &Page, x: i16, y: i16) -> usize {
    let inside = |area: &Rect| area.x <= x && x < area.right() && area.y <= y && y < area.bottom();
    page.touch.iter().find(|(area, _)| inside(area)).expect("something is there").1
}

#[test]
fn everything_fits_in_both_directions() {
    for screen in [SCREEN, Rect::new(0, 40, 800, 440)] {
        for (brightness, warmth) in [(None, None), (Some(0), None), (Some(1), Some(50)), (Some(100), Some(100))] {
            for missing in [vec![], vec![Control::Light], vec![Control::Night, Control::Bluetooth]] {
                shown(&mut Fake { brightness, warmth, missing, ..Fake::default() }, screen);
            }
        }
    }
}

#[test]
fn a_finger_moves_the_light() {
    let mut controls = Fake { brightness: Some(40), warmth: Some(51), ..Fake::default() };
    let page = shown(&mut controls, SCREEN);
    assert!(page.texts.contains(&"51%".into()));
    let (slider, value) = page.touch[1];
    assert!(slider.width > SCREEN.width / 2);
    assert!(touch(value, Some(500), &mut controls));
    assert!(!touch(value, Some(501), &mut controls), "Nothing is different");
    assert_eq!(controls.brightness, Some(50));
    touch(value, Some(1000), &mut controls);
    assert!(!step(true, &mut controls));
    assert!(step(false, &mut controls));
    assert_eq!((controls.brightness, controls.warmth), (Some(99), Some(51)));
}

#[test]
fn what_picco_does_without_leaves_no_gap() {
    let mut controls = Fake { missing: vec![Control::Light], ..Fake::default() };
    let page = shown(&mut controls, SCREEN);
    assert!(!page.texts.contains(&"Light".into()));
    let y = page.touch[1].0.y + 1;
    for x in [30, SCREEN.width / 2, SCREEN.width - 30] {
        assert!(touch(value_at(&page, x, y), None, &mut controls));
    }
    assert_eq!(controls.pressed, [Control::Night, Control::Refresh, Control::Bluetooth]);
}

#[test]
fn a_touch_says_how_the_text_is_turned() {
    for (feels, words) in [(true, &["Auto", "Portrait", "Landscape"][..]), (false, &["Portrait", "Landscape"])] {
        let mut controls = Fake { feels, ..Fake::default() };
        let page = shown(&mut controls, SCREEN);
        let places = &page.touch[page.touch.len() - words.len()..];
        assert!(words.iter().all(|word| page.texts.contains(&(*word).into())));
        assert!(!touch(places[words.len() - 2].1, None, &mut controls), "It is so already");
        assert!(touch(places[words.len() - 1].1, None, &mut controls));
        assert_eq!(controls.turn, Turn::Landscape);
        if feels {
            touch(places[0].1, None, &mut controls);
            assert_eq!(controls.turn, Turn::Auto);
        }
    }
}

#[test]
fn a_touch_below_closes_it() {
    let mut controls = Fake { brightness: Some(40), ..Fake::default() };
    let page = shown(&mut controls, SCREEN);
    touch(value_at(&page, SCREEN.width / 2, SCREEN.bottom() - 40), None, &mut controls);
    assert!(controls.closed);
}
