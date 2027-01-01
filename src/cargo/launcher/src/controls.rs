//! What comes down from the top of every screen: the light, and what is turned on and off most often.

use paperside_ui::canvas::{Canvas, Icon, Rect};
use paperside_ui::input::{choice::Choice, slider::Slider, toggle::Toggle};
use paperside_ui::presentation::sheet::Sheet;
use paperside_ui::tokens::{radii, spacing};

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
    (Control::Refresh, "Refresh", Icon::Sync),
    (Control::Bluetooth, "Remote", Icon::Bluetooth),
];

const TURNS: [(Turn, &str); 3] = [(Turn::Auto, "Auto"), (Turn::Portrait, "Portrait"), (Turn::Landscape, "Landscape")];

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
            let (turn, _) = TURNS[value - TURN];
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
    const HANDLE: Rect = Rect::new(0, 0, spacing::XXL, spacing::XXS);
    let mut levels = Vec::new();
    for (at, (level, title)) in LEVELS.into_iter().enumerate() {
        levels.extend(controls.level(level).map(|percent| Slider { title, percent, value: LEVEL + at }));
    }
    let mut toggles = Vec::new();
    for (at, (control, title, icon)) in CONTROLS.into_iter().enumerate() {
        toggles.extend(controls.control(control).map(|on| Toggle { title, icon, on, value: CONTROL + at }));
    }
    // A screen that is turned has no room for one below the other.
    let (in_a_row, rows) =
        if screen.width > screen.height { (levels.len(), levels.len().min(1)) } else { (1, levels.len()) };
    let height = rows as i16 * (Slider::HEIGHT + spacing::S)
        + spacing::S
        + Toggle::HEIGHT
        + spacing::M
        + Choice::HEIGHT
        + spacing::L;
    let area = Sheet { close: CLOSE }.draw_from_top(canvas, screen, height + HANDLE.height);
    let mut y = area.y;
    for sliders in levels.chunks(in_a_row.max(1)) {
        let row = Rect { y, height: Slider::HEIGHT, ..area };
        for (place, slider) in row.columns(sliders.len() as i16, spacing::XL).zip(sliders) {
            slider.draw(canvas, place);
        }
        y += Slider::HEIGHT + spacing::S;
    }
    let row = Rect { y: y + spacing::S, height: Toggle::HEIGHT, ..area };
    for (place, toggle) in row.columns(toggles.len().max(1) as i16, spacing::S).zip(toggles) {
        toggle.draw(canvas, place);
    }
    let turn = controls.turn();
    let turns = if controls.feels() { &TURNS[..] } else { &TURNS[1..] };
    let words: Vec<&str> = turns.iter().map(|(_, word)| *word).collect();
    let chosen = turns.iter().position(|(other, _)| *other == turn).unwrap_or(0);
    let row = Rect { y: row.bottom() + spacing::M, height: Choice::HEIGHT, ..area };
    Choice { words: &words, chosen, value: CONTROL - turns.len() }.draw(canvas, row);
    // It goes back to where it came from.
    let x = area.x + (area.width - HANDLE.width) / 2;
    canvas.fill(Rect { x, y: area.bottom() - HANDLE.height, ..HANDLE }, radii::TILE.min(1));
}
