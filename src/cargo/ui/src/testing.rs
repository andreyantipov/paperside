//! A screen that remembers what was drawn and finds what is wrong with its grid.

use crate::canvas::{Align, Canvas, Icon, Picture, Rect, Style};
use crate::navigation::page::page;
use crate::tokens::{sizes, spacing};

/// Picco's screen below the clock.
pub const SCREEN: Rect = Rect::new(0, 48, 480, 752);
/// The system keeps this many places of a touch for a screen and drops those that come later. A patch of `UiAppHost.h` has
/// the same number.
pub const MOST: usize = 40;

#[derive(Default)]
pub struct Page {
    pub texts: Vec<String>,
    pub covers: Vec<String>,
    pub codes: Vec<String>,
    pub touch: Vec<(Rect, usize)>,
    pub sheets: Vec<Rect>,
    /// Where each of the texts is.
    places: Vec<Rect>,
    words: Vec<Rect>,
    /// What something stands on. That is in line with the rest, so the edge around it reaches into the margin.
    plates: Vec<Rect>,
    /// Their edges are not in line with anything.
    centered: Vec<Rect>,
    lines: Vec<Rect>,
    /// Smaller than a finger, as an icon is: their edges say nothing about the grid.
    signs: Vec<Rect>,
    /// What was wrong with what something else lies over by now, and how much of it could be touched.
    below: Vec<String>,
    touch_below: usize,
    /// If it is not `SCREEN`.
    screen: Option<Rect>,
}

impl Canvas for Page {
    fn text(&mut self, area: Rect, text: &str, style: Style) {
        self.texts.push(text.into());
        self.places.push(area);
        if style.align == Align::Center { self.centered.push(area) } else { self.words.push(area) }
    }
    fn text_height(&mut self, text: &str, style: Style, width: i16) -> i16 {
        let lines = (text.chars().count() * 12).div_ceil(width as usize);
        24 * lines.clamp(1, style.lines.into()) as i16
    }
    fn text_width(&mut self, text: &str, _: Style) -> i16 {
        (text.chars().count() * 10).try_into().unwrap_or(i16::MAX)
    }
    fn pattern(&mut self, area: Rect) {
        self.sheets.push(area);
    }
    fn stroke(&mut self, area: Rect, _: u8, _: u8) {
        self.shape(area);
    }
    fn fill(&mut self, area: Rect, _: u8) {
        // What fills a part of a frame ends where a value does.
        if self.lines.iter().any(|frame| within(area, *frame)) { self.signs.push(area) } else { self.shape(area) }
    }
    fn clear(&mut self, area: Rect, _: u8) {
        self.cover_with(area);
        self.sheets.push(area);
    }
    fn lift(&mut self) {
        self.below = self.problems();
        self.touch_below = self.touch.len();
        for shapes in [&mut self.words, &mut self.centered, &mut self.lines, &mut self.signs] {
            shapes.clear();
        }
    }
    fn raise(&mut self, area: Rect, _: u8) {
        self.cover_with(area);
        self.plates.push(area);
        self.shape(area);
    }
    fn icon(&mut self, _: Icon, x: i16, y: i16, _: bool) {
        self.centered.push(Rect::new(x, y, Icon::SIZE, Icon::SIZE));
    }
    fn picture(&mut self, _: &Picture, x: i16, y: i16, white: bool) {
        self.icon(Icon::Books, x, y, white);
    }
    fn cover(&mut self, _: usize, path: &str, area: Rect) -> bool {
        self.covers.push(path.into());
        self.lines.push(area);
        true
    }
    fn code(&mut self, area: Rect, text: &str) {
        self.codes.push(text.into());
        self.centered.push(area);
    }
    fn touchable(&mut self, area: Rect, value: usize) {
        self.touch.push((area, value));
    }
    fn holdable(&mut self, area: Rect, value: usize) {
        self.touchable(area, value);
    }
    fn slidable(&mut self, area: Rect, value: usize) {
        self.touchable(area, value);
    }
}

impl Page {
    /// For a screen that is turned, for example.
    pub fn on(screen: Rect) -> Self {
        Self { screen: Some(screen), ..Self::default() }
    }

    /// What a touch on these words means. Of several that are the same, the last one lies over the others.
    pub fn touched(&self, words: &str) -> Option<usize> {
        let at = self.texts.iter().rposition(|text| text == words)?;
        let holds = |(area, _): &&(Rect, usize)| overlap(*area, self.places[at]);
        self.touch.iter().rev().find(holds).map(|(_, value)| *value)
    }

    fn cover_with(&mut self, area: Rect) {
        if self.words.iter().chain(&self.centered).any(|below| overlap(*below, area)) {
            self.lift();
        }
    }

    fn shape(&mut self, area: Rect) {
        // The edge of a sheet is as wide as the sheet.
        if self.sheets.iter().any(|sheet| (sheet.x, sheet.width) == (area.x, area.width)) {
            return;
        }
        let small = area.width < sizes::TOUCH && area.height < sizes::TOUCH;
        if small { self.signs.push(area) } else { self.lines.push(area) }
    }

    pub fn problems(&self) -> Vec<String> {
        let mut problems = self.below.clone();
        if self.touch.len() > MOST {
            problems.push(format!("{} places to touch, and there is room for {MOST}", self.touch.len()));
        }
        let touch: Vec<Rect> = self.touch[self.touch_below..].iter().map(|(area, _)| *area).collect();
        let words: Vec<Rect> = self.words.iter().chain(&self.centered).copied().collect();

        // The line around what the buttons are on is outside of it.
        let screen = self.screen.unwrap_or(SCREEN);
        let margins = page(screen);
        // What hangs from the status bar belongs to it, and begins where the screen does.
        let hangs = |area: &Rect| {
            let holds = |plate: &Rect| plate.y == screen.y && within(*area, *plate);
            self.plates.iter().any(holds)
        };
        // The days of a week go from edge to edge of the screen: nobody sees the area of a touch.
        let is_wide = |area: &Rect| touch.contains(area) && within(*area, screen);
        for area in touch.iter().chain(&words).chain(&self.lines).chain(&self.signs) {
            let out = if self.plates.contains(area) { spacing::S } else { spacing::XS };
            let inside = margins.inset(-out);
            let fits = is_wide(area) || area.x >= inside.x && area.right() <= inside.right();
            if hangs(area) {
                continue;
            }
            if !fits || area.y < inside.y || area.bottom() > inside.bottom() || area.width <= 0 || area.height <= 0 {
                problems.push(format!("outside of the margins: {area:?}"));
            }
        }
        for area in &touch {
            // A finger finds a line that goes from edge to edge more easily, also one of two parts.
            let line = touch.iter().filter(|other| (other.y, other.height) == (area.y, area.height));
            let is_line = line.map(|part| part.width).sum::<i16>() == margins.width;
            let least = if is_line { sizes::FIELD } else { sizes::TOUCH };
            if area.width < sizes::TOUCH || area.height < least {
                problems.push(format!("too small for a finger: {area:?}"));
            }
        }
        for (what, areas) in [("buttons", &touch), ("texts", &words)] {
            for (one, other) in pairs(areas) {
                if overlap(one, other) {
                    problems.push(format!("{what} on top of each other: {one:?} {other:?}"));
                }
            }
        }
        let edges: Vec<Rect> = touch.iter().chain(&self.words).chain(&self.lines).copied().collect();
        for (one, other) in pairs(&edges) {
            for (side, off) in [("left", one.x - other.x), ("right", one.right() - other.right())] {
                if off != 0 && off.abs() < spacing::XS {
                    problems.push(format!("{side} edges almost in line: {one:?} {other:?}"));
                }
            }
        }
        for row in touch.chunk_by(|one, other| one.y == other.y && one.height == other.height) {
            let mut row = row.to_vec();
            row.sort_by_key(|area| area.x);
            let gaps: Vec<i16> = row.windows(2).map(|two| two[1].x - two[0].right()).collect();
            // Without any gap they are the cells of one table.
            if gaps.iter().any(|gap| *gap != gaps[0] || (*gap < spacing::S && *gap != 0)) {
                problems.push(format!("uneven or narrow gaps in a row: {gaps:?}"));
            }
        }
        problems
    }
}

const fn within(one: Rect, other: Rect) -> bool {
    one.x >= other.x && one.right() <= other.right() && one.y >= other.y && one.bottom() <= other.bottom()
}

const fn overlap(one: Rect, other: Rect) -> bool {
    one.x < other.right() && other.x < one.right() && one.y < other.bottom() && other.y < one.bottom()
}

fn pairs(areas: &[Rect]) -> impl Iterator<Item = (Rect, Rect)> {
    areas.iter().enumerate().flat_map(|(at, one)| areas[at + 1..].iter().map(|other| (*one, *other)))
}
