//! What comes down from the top of every screen: the light, and what is turned on and off most often.

use paperside_ui::canvas::{Canvas, Icon, Rect};
use paperside_ui::input::cells::{Cell, Cells};
use paperside_ui::input::slider::Slider;
use paperside_ui::presentation::sheet::Sheet;
use paperside_ui::tokens::spacing;

use crate::turn::Turn;

/// Both are in percent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Level {
    Brightness = 0,
    Warmth = 1,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Control {
    /// White text on black.
    Night = 0,
    /// Draws everything anew, without traces of what was there.
    Refresh = 1,
    /// For a remote control that turns pages.
    Bluetooth = 2,
    /// It comes back as bright as it was.
    Light = 3,
}

/// What the device has of all this, and what it is now.
pub trait Controls {
    fn level(&mut self, level: Level) -> Option<u8>;
    fn set_level(&mut self, level: Level, percent: u8);
    /// Whether it is on. Nothing if Picco does without it, or if its slide switch does it.
    fn control(&mut self, control: Control) -> Option<bool>;
    /// Turns it on or off, or does it.
    fn press(&mut self, control: Control);
    /// Whether it can find out by itself how somebody holds it.
    fn feels(&mut self) -> bool;
    fn turn(&mut self) -> Turn;
    fn set_turn(&mut self, turn: Turn);
    fn close(&mut self);
}

const LEVELS: [(Level, &str); 2] = [(Level::Brightness, "Brightness"), (Level::Warmth, "Warmth")];
const CONTROLS: [(Control, &str, Icon); 4] = [
    (Control::Light, "Light", Icon::Light),
    (Control::Night, "Night", Icon::Night),
    (Control::Refresh, "Refresh", Icon::Refresh),
    (Control::Bluetooth, "Remote", Icon::Bluetooth),
];

const TURNS: [(Turn, &str, Icon); 3] = [
    (Turn::Auto, "Auto", Icon::Auto),
    (Turn::Portrait, "Portrait", Icon::Portrait),
    (Turn::Landscape, "Landscape", Icon::Landscape),
];

/// What a touch means. The levels follow, then how the text is turned, and the controls.
const CLOSE: usize = 0;
const LEVEL: usize = 1;
const TURN: usize = LEVEL + LEVELS.len();
const CONTROL: usize = TURN + TURNS.len();

/// `along` is how far to the right a slider was touched, from 0 to 1000. Returns whether all must be drawn again.
pub fn touch(value: usize, along: Option<u16>, controls: &mut dyn Controls) -> bool {
    match value {
        CLOSE => controls.close(),
        LEVEL..TURN => {
            let (level, _) = LEVELS[value - LEVEL];
            let Some(along) = along else { return false };
            let before = controls.level(level);
            controls.set_level(level, ((along.min(1000) + 5) / 10) as u8);
            return controls.level(level) != before;
        }
        TURN..CONTROL => {
            let (turn, ..) = TURNS[value - TURN];
            let is_new = controls.turn() != turn;
            controls.set_turn(turn);
            return is_new;
        }
        _ => {
            let Some((control, ..)) = CONTROLS.get(value - CONTROL) else { return false };
            controls.press(*control);
            return true;
        }
    }
    false
}

/// The buttons beside the screen make it brighter and darker.
pub fn step(more: bool, controls: &mut dyn Controls) -> bool {
    let Some(before) = controls.level(Level::Brightness) else { return false };
    let next = if more { before.saturating_add(1).min(100) } else { before.saturating_sub(1) };
    controls.set_level(Level::Brightness, next);
    controls.level(Level::Brightness) != Some(before)
}

pub fn draw(canvas: &mut dyn Canvas, screen: Rect, controls: &mut dyn Controls) {
    let mut levels = Vec::new();
    for (at, (level, title)) in LEVELS.into_iter().enumerate() {
        levels.extend(controls.level(level).map(|percent| Slider { title, percent, value: LEVEL + at }));
    }
    let mut display = Vec::new();
    for (at, (control, name, icon)) in CONTROLS.into_iter().enumerate() {
        display.extend(controls.control(control).map(|on| Cell { name, icon, on, value: CONTROL + at }));
    }
    let (feels, now) = (controls.feels(), controls.turn());
    // Picco is as it was held last, until somebody says something else.
    let now = if now == Turn::Auto && !feels { Turn::Portrait } else { now };
    let rotation: Vec<Cell> = TURNS
        .into_iter()
        .enumerate()
        .filter(|(_, (turn, ..))| feels || *turn != Turn::Auto)
        .map(|(at, (turn, name, icon))| Cell { name, icon, on: turn == now, value: TURN + at })
        .collect();
    let groups = [Cells { title: "Display", cells: &display }, Cells { title: "Rotation", cells: &rotation }];
    let groups: Vec<&Cells> = groups.iter().filter(|group| !group.cells.is_empty()).collect();

    // A screen that is turned has no room for one below the other.
    let in_a_row = if screen.width > screen.height { 2 } else { 1 };
    let rows = |count: usize, height: i16| count.div_ceil(in_a_row) as i16 * (height + spacing::M);
    let height = rows(levels.len(), Slider::HEIGHT) + rows(groups.len(), Cells::HEIGHT) - spacing::M;
    let mut area = Sheet { close: CLOSE }.draw_from_top(canvas, screen, height);
    for sliders in levels.chunks(in_a_row) {
        for (place, slider) in area.columns(in_a_row as i16, spacing::XL).zip(sliders) {
            slider.draw(canvas, Rect { height: Slider::HEIGHT, ..place });
        }
        area.y += Slider::HEIGHT + spacing::M;
    }
    for groups in groups.chunks(in_a_row) {
        for (place, group) in area.columns(in_a_row as i16, spacing::XL).zip(groups) {
            group.draw(canvas, Rect { height: Cells::HEIGHT, ..place });
        }
        area.y += Cells::HEIGHT + spacing::M;
    }
}
