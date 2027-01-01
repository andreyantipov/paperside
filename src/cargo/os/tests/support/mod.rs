//! A screen that remembers what was drawn and finds what is wrong with its grid.

use paperside_os::canvas::{Canvas, Icon, Rect, Style};
use paperside_os::tokens::{sizes, spacing};
use paperside_os::ui::navigation::page::page;

/// Picco's screen below the clock.
pub const SCREEN: Rect = Rect::new(0, 30, 480, 770);

#[derive(Default)]
pub struct Page {
    pub texts: Vec<String>,
    pub covers: Vec<String>,
    pub codes: Vec<String>,
    pub touch: Vec<(Rect, usize)>,
    pub sheets: Vec<Rect>,
    words: Vec<Rect>,
    /// Their edges are not in line with anything.
    centered: Vec<Rect>,
    lines: Vec<Rect>,
    /// Smaller than a finger, as an icon is: their edges say nothing about the grid.
    signs: Vec<Rect>,
    /// If it is not `SCREEN`.
    screen: Option<Rect>,
}

impl Canvas for Page {
    fn text(&mut self, area: Rect, text: &str, style: Style) {
        self.texts.push(text.into());
        if style.centered { self.centered.push(area) } else { self.words.push(area) }
    }
    fn text_height(&mut self, text: &str, style: Style, width: i16) -> i16 {
        let lines = (text.chars().count() as i16 * 12 + width - 1) / width;
        24 * lines.clamp(1, style.lines.into())
    }
    fn stroke(&mut self, area: Rect, _: u8, _: u8) {
        self.shape(area);
    }
    fn fill(&mut self, area: Rect, _: u8) {
        self.shape(area);
    }
    fn sheet(&mut self, area: Rect) {
        self.sheets.push(area);
    }
    fn icon(&mut self, _: Icon, x: i16, y: i16) {
        self.centered.push(Rect::new(x, y, Icon::SIZE, Icon::SIZE));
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
}

impl Page {
    #[allow(dead_code, reason = "not every test turns the screen")]
    pub fn on(screen: Rect) -> Self {
        Self { screen: Some(screen), ..Self::default() }
    }

    fn shape(&mut self, area: Rect) {
        let small = area.width < sizes::TOUCH && area.height < sizes::TOUCH;
        if small { self.signs.push(area) } else { self.lines.push(area) }
    }

    pub fn problems(&self) -> Vec<String> {
        let mut problems = Vec::new();
        let touch: Vec<Rect> = self.touch.iter().map(|(area, _)| *area).collect();
        let words: Vec<Rect> = self.words.iter().chain(&self.centered).copied().collect();

        // The line around what the buttons are on is outside of it.
        let inside = page(self.screen.unwrap_or(SCREEN)).inset(-spacing::XS);
        for area in touch.iter().chain(&words).chain(&self.lines).chain(&self.signs) {
            let fits = area.x >= inside.x && area.right() <= inside.right();
            if !fits || area.y < inside.y || area.bottom() > inside.bottom() || area.width <= 0 || area.height <= 0 {
                problems.push(format!("outside of the margins: {area:?}"));
            }
        }
        for area in &touch {
            if area.width < sizes::TOUCH || area.height < sizes::TOUCH {
                problems.push(format!("too small for a finger: {area:?}"));
            }
        }
        for (what, areas) in [("buttons", &touch), ("texts", &words)] {
            for (one, other) in pairs(areas) {
                if one.x < other.right() && other.x < one.right() && one.y < other.bottom() && other.y < one.bottom() {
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
            if gaps.iter().any(|gap| *gap != gaps[0] || *gap < spacing::S) {
                problems.push(format!("uneven or narrow gaps in a row: {gaps:?}"));
            }
        }
        problems
    }
}

fn pairs(areas: &[Rect]) -> impl Iterator<Item = (Rect, Rect)> {
    areas.iter().enumerate().flat_map(|(at, one)| areas[at + 1..].iter().map(|other| (*one, *other)))
}
