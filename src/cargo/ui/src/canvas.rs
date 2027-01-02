//! What a screen can draw. FreeInkUI does the work on the device.

use crate::presentation::menu::Item;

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
    /// Only for digits that are an image themselves.
    Large = 3,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Icon {
    Settings = 0,
    Night = 1,
    Sync = 2,
    Bluetooth = 3,
    Books = 4,
    List = 5,
    Covers = 6,
    Home = 7,
    Light = 8,
    Back = 9,
    Plus = 10,
    More = 11,
    Refresh = 12,
    Auto = 13,
    Portrait = 14,
    Landscape = 15,
    Forward = 16,
    Keys = 17,
    Wifi = 18,
    Clock = 19,
    Update = 20,
    About = 21,
}

impl Icon {
    pub const SIZE: i16 = 32;
    /// Around what is drawn in it, so that the drawing ends at an edge and not its place.
    pub const ROOM: i16 = 4;
}

/// As large as an icon: 32 rows of 32 from the top left, and black where a bit is set.
pub type Picture = [u32; Icon::SIZE as usize];

/// What fills the whole plate of an app, as the page of a calendar does: 39 rows of 39 from the top left. Each of them is
/// two pixels, as on the first Macs, and the edge of the plate is a part of it.
pub type Face = [u64; FACE];
pub const FACE: usize = 39;

/// An icon of Picco, or one that an app brings along. Only a face fills its plate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Image {
    Icon(Icon),
    Picture(Picture),
    Face(Face),
}

impl Image {
    /// Rows of letters, in which `#` is black. Their number says what it is.
    pub fn from_rows<'a>(rows: impl ExactSizeIterator<Item = &'a str>) -> Option<Self> {
        fn read<'a, const ROWS: usize>(rows: impl Iterator<Item = &'a str>) -> Option<[u64; ROWS]> {
            let mut all = [0; ROWS];
            for (bits, row) in all.iter_mut().zip(rows) {
                let row = Some(row).filter(|row| row.len() == ROWS)?;
                *bits = row.bytes().fold(0, |bits, letter| bits << 1 | u64::from(letter == b'#'));
            }
            Some(all)
        }
        match rows.len() {
            FACE => read(rows).map(Self::Face),
            32 => read::<32>(rows).map(|rows| Self::Picture(rows.map(|row| row as u32))),
            _ => None,
        }
    }

    /// The other way round. There are none of an icon that is not brought along.
    pub fn rows(&self) -> Vec<String> {
        let letters = |bits: u64, width: usize| format!("{bits:0width$b}").replace('0', ".").replace('1', "#");
        match self {
            Self::Icon(_) => Vec::new(),
            Self::Picture(rows) => rows.iter().map(|row| letters(u64::from(*row), rows.len())).collect(),
            Self::Face(rows) => rows.iter().map(|row| letters(*row, rows.len())).collect(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Align {
    Left = 0,
    Center = 1,
    Right = 2,
}

/// How a text looks. It wraps at the width of its area and ends with "…" after `lines`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
pub struct Style {
    pub font: Font,
    pub bold: bool,
    pub align: Align,
    pub lines: u8,
    /// On black.
    pub white: bool,
}

impl Style {
    pub const fn new(font: Font) -> Self {
        Self { font, bold: false, align: Align::Left, lines: 1, white: false }
    }
    pub const fn bold(self) -> Self {
        Self { bold: true, ..self }
    }
    pub const fn white(self) -> Self {
        Self { white: true, ..self }
    }
    pub const fn centered(self) -> Self {
        Self { align: Align::Center, ..self }
    }
    /// For a value at the end of a row.
    pub const fn at_end(self) -> Self {
        Self { align: Align::Right, ..self }
    }
    pub const fn lines(self, lines: u8) -> Self {
        Self { lines, ..self }
    }
}

pub trait Canvas {
    fn text(&mut self, area: Rect, text: &str, style: Style);
    /// The height that the text takes at this width.
    fn text_height(&mut self, text: &str, style: Style, width: i16) -> i16;
    /// How wide one line of it is.
    fn text_width(&mut self, text: &str, style: Style) -> i16;
    fn stroke(&mut self, area: Rect, line: u8, radius: u8);
    fn fill(&mut self, area: Rect, radius: u8);
    /// White paper over what is there.
    fn clear(&mut self, area: Rect, radius: u8);
    /// Dots, which stand for gray. They are behind something, never under a text.
    fn pattern(&mut self, area: Rect);
    /// What is drawn from here on lies over everything that is there, and has a grid of its own.
    fn lift(&mut self) {}
    /// A plate that lies over the page. Its shadow is hard, as in the first black and white systems: Picco has no gray
    /// that comes as fast.
    fn raise(&mut self, area: Rect, radius: u8) {
        const SHADOW: i16 = 2;
        self.fill(Rect { x: area.x + SHADOW, y: area.y + SHADOW, ..area }, radius);
        self.clear(area, radius);
        self.stroke(area, 2, radius);
    }
    fn icon(&mut self, icon: Icon, x: i16, y: i16, white: bool);
    fn picture(&mut self, picture: &Picture, x: i16, y: i16, white: bool);
    fn image(&mut self, image: &Image, x: i16, y: i16) {
        match image {
            Image::Icon(icon) => self.icon(*icon, x, y, false),
            Image::Picture(picture) => self.picture(picture, x, y, false),
            Image::Face(face) => self.face(face, x, y),
        }
    }
    fn face(&mut self, face: &Face, x: i16, y: i16) {
        const DOT: i16 = 2;
        for (row, bits) in face.iter().enumerate() {
            let is_black = |at: usize| bits >> (FACE - 1 - at) & 1 != 0;
            let mut at = 0;
            while at < FACE {
                let length = (at..FACE).take_while(|at| is_black(*at)).count();
                if length > 0 {
                    let (left, top) = (x + at as i16 * DOT, y + row as i16 * DOT);
                    self.fill(Rect::new(left, top, length as i16 * DOT, DOT), 0);
                }
                at += length + 1;
            }
        }
    }
    /// Draws a cover image. `slot` names its place in the cache. `false` if it cannot be read.
    fn cover(&mut self, slot: usize, path: &str, area: Rect) -> bool;
    /// Draws a QR code in the middle of a square.
    fn code(&mut self, area: Rect, text: &str);
    /// A tap in this area arrives at the screen as `value`.
    fn touchable(&mut self, area: Rect, value: usize);
    /// The same, and a long touch arrives as well.
    fn holdable(&mut self, area: Rect, value: usize);
    /// As `touchable`, and a finger that moves in it tells all the time how far to the right it is.
    fn slidable(&mut self, area: Rect, value: usize);

    /// What hangs from the name of the app in the status bar, as long as this page is on the screen.
    fn menu(&mut self, items: &[Item]);

    /// Draws a text at the top of a column and returns where the next one starts.
    fn paragraph(&mut self, x: i16, y: i16, width: i16, text: &str, style: Style) -> i16 {
        let height = self.text_height(text, style, width);
        self.text(Rect::new(x, y, width, height), text, style);
        y + height
    }
}
