//! How an app that is released apart from Picco and the system pass things to each other, in numbers. Both sides read it
//! here. What is released stays as it is: a change that breaks older apps gets another name for `SYSTEM`.

use crate::app::{BACK, Input};
use crate::canvas::{Align, Font, Icon, Style};
use crate::presentation::menu::Item;

/// What an app imports the functions of the system from.
pub const SYSTEM: &str = "paperside1";

impl Style {
    pub const fn to_wire(self) -> i32 {
        let look = self.bold as u8 | (self.white as u8) << 1;
        i32::from_le_bytes([self.font as u8, look, self.align as u8, self.lines])
    }
    /// What is unknown looks as plain as possible.
    pub const fn from_wire(wire: i32) -> Self {
        let [font, look, align, lines] = wire.to_le_bytes();
        let font = match font {
            0 => Font::Footnote,
            2 => Font::Title,
            3 => Font::Large,
            _ => Font::Body,
        };
        let align = match align {
            1 => Align::Center,
            2 => Align::Right,
            _ => Align::Left,
        };
        Self { font, bold: look & 1 != 0, align, lines, white: look & 2 != 0 }
    }
}

impl Icon {
    const ALL: [Self; 22] = [
        Self::Settings,
        Self::Night,
        Self::Sync,
        Self::Bluetooth,
        Self::Books,
        Self::List,
        Self::Covers,
        Self::Home,
        Self::Light,
        Self::Back,
        Self::Plus,
        Self::More,
        Self::Refresh,
        Self::Auto,
        Self::Portrait,
        Self::Landscape,
        Self::Forward,
        Self::Keys,
        Self::Wifi,
        Self::Clock,
        Self::Update,
        Self::About,
    ];
    pub fn from_wire(wire: i32) -> Option<Self> {
        Self::ALL.into_iter().find(|icon| *icon as i32 == wire)
    }
}

/// A menu is a text with a line for each of its own. What begins a line says how it is.
const CHOSEN: u8 = 1;
const APART: u8 = 2;

pub fn menu_to_wire(items: &[Item]) -> String {
    let line = |Item { name, chosen, apart }: &Item| {
        let look = if *chosen { CHOSEN } else { 0 } | if *apart { APART } else { 0 };
        format!("{look}{}", name.replace('\n', " "))
    };
    items.iter().map(line).collect::<Vec<_>>().join("\n")
}

/// What is wrong is left out, and so is what the screen has no room for.
pub fn menu_from_wire(text: &str) -> Vec<Item> {
    const MOST: usize = 8;
    let item = |line: &str| {
        let look = line.bytes().next().filter(|look| (b'0'..=b'3').contains(look))? - b'0';
        let name = line[1..].trim();
        let item = Item { name: name.to_owned().into(), chosen: look & CHOSEN != 0, apart: look & APART != 0 };
        (!name.is_empty()).then_some(item)
    };
    text.lines().filter_map(item).take(MOST).collect()
}

impl Input {
    pub const fn to_wire(self) -> (i32, i32) {
        match self {
            Self::Tap(value) => (0, value as i32),
            Self::Next => (1, 0),
            Self::Previous => (2, 0),
            Self::Confirm => (3, 0),
            Self::Back => (4, 0),
            Self::Turn { forward } => (5, forward as i32),
            Self::Hold(value) => (6, value as i32),
            Self::Action(action) => (7, action as i32),
            Self::Changed => (8, 0),
            Self::Typed => (9, 0),
            Self::Menu(line) => (10, line as i32),
        }
    }
    pub const fn from_wire(kind: i32, value: i32) -> Option<Self> {
        Some(match kind {
            // The step back in the window of an app is the same as every other.
            0 if value == BACK as i32 => Self::Back,
            0 => Self::Tap(value as usize),
            1 => Self::Next,
            2 => Self::Previous,
            3 => Self::Confirm,
            4 => Self::Back,
            5 => Self::Turn { forward: value != 0 },
            6 if value >= 0 => Self::Hold(value as usize),
            7 if value >= 0 => Self::Action(value as usize),
            8 => Self::Changed,
            9 => Self::Typed,
            10 if value >= 0 => Self::Menu(value as usize),
            _ => return None,
        })
    }
}
