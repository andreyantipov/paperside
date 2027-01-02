//! What a page is made of: lines that can be touched, as many as fit, and what is at the end of each.

use std::borrow::Cow;

use paperside_ui::canvas::{Canvas, Icon, Rect};
use paperside_ui::collection::rows::Rows;
use paperside_ui::layout::list::{End, Row};

/// As many as fit below a title, on a screen that stands.
pub const MOST: usize = 8;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Ending {
    #[default]
    Nothing,
    Tick,
    Text(String),
    Word(Cow<'static, str>),
    Forward(Cow<'static, str>),
    Switch(bool),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Line {
    pub title: Cow<'static, str>,
    pub icon: Option<Icon>,
    pub ending: Ending,
    pub holds: bool,
}

impl Line {
    pub fn new(title: impl Into<Cow<'static, str>>, ending: Ending) -> Self {
        Self { title: title.into(), ending, ..Self::default() }
    }
}

/// Where a line is, if it is on the page that is shown.
pub fn place(at: usize, rows: &Rows, area: Rect) -> Rect {
    let row = at.saturating_sub(rows.shown().start) as i16;
    Rect { y: area.y + row * Row::HEIGHT, height: Row::HEIGHT, ..area }
}

/// The value of a touch is the number of the line.
pub fn draw<'a>(lines: impl Iterator<Item = &'a Line>, rows: &Rows, canvas: &mut dyn Canvas, area: Rect) {
    for (at, line) in lines.enumerate().skip(rows.shown().start).take(rows.shown().len()) {
        let end = match &line.ending {
            Ending::Nothing => End::Nothing,
            Ending::Tick => End::Tick,
            Ending::Text(text) => End::Text(text),
            Ending::Word(word) => End::Word(word),
            Ending::Forward(word) => End::Forward(word),
            Ending::Switch(on) => End::Switch(*on),
        };
        let focus = rows.cursor() == Some(at);
        let Line { title, icon, holds, .. } = line;
        Row { title, icon: *icon, level: 0, end, focus, value: at, holds: *holds }.draw(canvas, place(at, rows, area));
    }
}
