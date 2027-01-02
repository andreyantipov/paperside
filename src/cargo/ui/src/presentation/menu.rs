use std::borrow::Cow;

use crate::LINE;
use crate::canvas::{Canvas, Font, Rect, Style};
use crate::layout::{line::Line, tick::Tick};
use crate::navigation::page::page;
use crate::tokens::{radii, sizes, spacing};

/// A line of a menu.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Item {
    pub name: Cow<'static, str>,
    /// How things are now, of several lines that change the same.
    pub chosen: bool,
    /// It begins another group, so nobody touches it by mistake with what is above it.
    pub apart: bool,
}

impl Item {
    pub fn new(name: impl Into<Cow<'static, str>>) -> Self {
        Self { name: name.into(), ..Self::default() }
    }
    pub fn chosen(self, chosen: bool) -> Self {
        Self { chosen, ..self }
    }
    pub fn apart(self) -> Self {
        Self { apart: true, ..self }
    }
}

/// What can be done with something. It stands beside that, or hangs from the status bar. A touch above or below puts it
/// away.
pub struct Menu<'a> {
    pub items: &'a [Item],
    /// Of a touch on the first one. The others follow.
    pub value: usize,
    /// Of a touch beside it.
    pub close: usize,
}

/// What hangs from the status bar, as if it were a part of it. Its left edge is that of the black behind what it hangs from.
pub struct Hanging {
    pub x: i16,
    /// Of a touch beside it.
    pub close: usize,
}

impl Hanging {
    /// From the edge of the plate to what is on it, as between the edge of the screen and a page.
    pub const PADDING: i16 = spacing::L;
    /// Around the mark and the name in the status bar, while they are white on black.
    pub const AROUND: i16 = spacing::S;
    /// As `statusMarkIcon` of the bridge.
    const MARK_WIDTH: i16 = 28;
    /// Where the black behind the mark begins, so that the mark itself is in line with the page, and where the black behind
    /// the name does.
    pub const MARK: i16 = spacing::L - Self::AROUND;
    pub const NAME: i16 = Self::MARK + Self::MARK_WIDTH + 2 * Self::AROUND;
    /// The line below the status bar is its upper edge.
    const EDGE: i16 = 2;

    /// Returns its plate.
    pub fn draw(&self, canvas: &mut dyn Canvas, screen: Rect, width: i16, height: i16) -> Rect {
        let plate = Rect::new(self.x, screen.y, width, height);
        put(canvas, screen, Rect { y: plate.y - Self::EDGE, height: height + Self::EDGE, ..plate }, 0, self.close);
        plate
    }
}

/// A plate over what is there, and around it what puts it away.
fn put(canvas: &mut dyn Canvas, screen: Rect, plate: Rect, radius: u8, close: usize) {
    let inside = page(screen);
    canvas.lift();
    canvas.raise(plate, radius);
    let top = Rect { height: plate.y - spacing::S - inside.y, ..inside };
    let y = plate.bottom() + spacing::S;
    for rest in [top, Rect { y, height: inside.bottom() - y, ..inside }] {
        if rest.height >= sizes::TOUCH {
            canvas.touchable(rest, close);
        }
    }
}

impl Menu<'_> {
    const WIDTH: i16 = 3 * sizes::TOUCH;
    /// Between two groups, with a line in the middle.
    const GAP: i16 = spacing::S;

    /// Under `tile`, or over it if there is more room.
    pub fn draw(&self, canvas: &mut dyn Canvas, screen: Rect, tile: Rect) {
        let inside = page(screen);
        let (width, height) = self.size(canvas, inside.width, spacing::L);
        // So that its other edge is not that of the next row of a list.
        let below = tile.bottom() + spacing::L;
        let y = if below + height <= inside.bottom() { below } else { tile.y - spacing::L - height };
        // In line with what it belongs to, on the side that has room.
        let x = if tile.x + width <= inside.right() { tile.x } else { tile.right() - width };
        let plate = Rect::new(x.max(inside.x), y, width, height);
        put(canvas, screen, plate, radii::TILE, self.close);
        self.lines(canvas, plate, spacing::L);
    }

    /// From the status bar, this far from the left.
    pub fn hang(&self, canvas: &mut dyn Canvas, screen: Rect, x: i16) {
        let (width, height) = self.size(canvas, page(screen).right() - x, Hanging::PADDING);
        let plate = Hanging { x, close: self.close }.draw(canvas, screen, width, height);
        self.lines(canvas, plate, Hanging::PADDING);
    }

    /// What is before the words, if something is chosen.
    fn before(&self) -> i16 {
        if self.items.iter().any(|item| item.chosen) { Tick::WIDTH + spacing::S } else { 0 }
    }

    fn size(&self, canvas: &mut dyn Canvas, most: i16, padding: i16) -> (i16, i16) {
        let style = Style::new(Font::Body);
        let widest = self.items.iter().map(|item| canvas.text_width(&item.name, style)).max().unwrap_or(0);
        let gaps = self.items.iter().skip(1).filter(|item| item.apart).count() as i16;
        let width = (widest + self.before() + 2 * padding).clamp(Self::WIDTH, most);
        (width, sizes::TOUCH * self.items.len() as i16 + Self::GAP * gaps)
    }

    fn lines(&self, canvas: &mut dyn Canvas, plate: Rect, padding: i16) {
        let style = Style::new(Font::Body);
        let mut y = plate.y;
        for (at, item) in self.items.iter().enumerate() {
            if item.apart && at > 0 {
                let line = y + (Self::GAP - i16::from(LINE)) / 2;
                Line.draw(canvas, Rect { y: line, ..plate });
                y += Self::GAP;
            }
            let row = Rect { y, height: sizes::TOUCH, ..plate };
            canvas.touchable(row, self.value + at);
            if item.chosen {
                Tick.draw(canvas, row.x + padding, row.y + (row.height - Tick::HEIGHT) / 2);
            }
            let x = row.x + padding + self.before();
            let width = row.right() - padding - x;
            let height = canvas.text_height(&item.name, style, width);
            canvas.text(Rect::new(x, row.y + (row.height - height) / 2, width, height), &item.name, style);
            y = row.bottom();
        }
    }
}
