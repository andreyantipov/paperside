//! What a screen can draw. FreeInkUI does the work on the device.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
pub struct Rect {
    pub x: i16,
    pub y: i16,
    pub width: i16,
    pub height: i16,
}

impl Rect {
    pub const fn new(x: i16, y: i16, width: i16, height: i16) -> Self {
        Self { x, y, width, height }
    }
    pub const fn right(&self) -> i16 {
        self.x + self.width
    }
    pub const fn bottom(&self) -> i16 {
        self.y + self.height
    }
    /// Smaller by `by` on every side; larger if it is negative.
    pub const fn inset(&self, by: i16) -> Self {
        Self::new(self.x + by, self.y + by, self.width - 2 * by, self.height - 2 * by)
    }
    /// Parts of it beside each other. What is left over goes to the last one, so the edges stay in line.
    pub fn columns(self, count: i16, gap: i16) -> impl Iterator<Item = Self> {
        let width = (self.width - (count - 1) * gap) / count;
        (0..count).map(move |at| {
            let x = self.x + at * (width + gap);
            Self { x, width: if at + 1 == count { self.right() - x } else { width }, ..self }
        })
    }
}

/// The text styles of the app that Picco has a font for. The fonts are bitmaps, so their sizes
/// are fixed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Font {
    Footnote = 0,
    Body = 1,
    Title = 2,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Icon {
    Settings = 0,
}

impl Icon {
    pub const SIZE: i16 = 32;
}

/// How a text looks. It wraps at the width of its area and ends with "…" after `lines`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
pub struct Style {
    pub font: Font,
    pub bold: bool,
    pub centered: bool,
    pub lines: u8,
}

impl Style {
    pub const fn new(font: Font) -> Self {
        Self { font, bold: false, centered: false, lines: 1 }
    }
    pub const fn bold(self) -> Self {
        Self { bold: true, ..self }
    }
    pub const fn centered(self) -> Self {
        Self { centered: true, ..self }
    }
    pub const fn lines(self, lines: u8) -> Self {
        Self { lines, ..self }
    }
}

pub trait Canvas {
    fn text(&mut self, area: Rect, text: &str, style: Style);
    /// The height that the text takes at this width.
    fn text_height(&mut self, text: &str, style: Style, width: i16) -> i16;
    fn stroke(&mut self, area: Rect, line: u8, radius: u8);
    fn fill(&mut self, area: Rect, radius: u8);
    /// White paper over what is there, with a line along its top.
    fn sheet(&mut self, area: Rect);
    fn icon(&mut self, icon: Icon, x: i16, y: i16);
    /// Draws a cover image. `slot` names its place in the cache. `false` if it cannot be read.
    fn cover(&mut self, slot: usize, path: &str, area: Rect) -> bool;
    /// Draws a QR code in the middle of a square.
    fn code(&mut self, area: Rect, text: &str);
    /// A tap in this area arrives at the screen as `value`.
    fn touchable(&mut self, area: Rect, value: usize);

    /// Draws a text at the top of a column and returns where the next one starts.
    fn paragraph(&mut self, x: i16, y: i16, width: i16, text: &str, style: Style) -> i16 {
        let height = self.text_height(text, style, width);
        self.text(Rect::new(x, y, width, height), text, style);
        y + height
    }
}
