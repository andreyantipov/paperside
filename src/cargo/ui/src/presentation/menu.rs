use crate::canvas::{Canvas, Font, Rect, Style};
use crate::layout::line::Line;
use crate::navigation::page::page;
use crate::tokens::{radii, sizes, spacing};

/// What can be done with something. It stands beside that, or hangs from the status bar. A touch above or below puts it
/// away.
pub struct Menu<'a> {
    pub items: &'a [&'a str],
    /// The first line of those that should not be touched by mistake. They stand apart from the others.
    pub apart: Option<usize>,
    /// Of a touch on the first one. The others follow.
    pub value: usize,
    /// Of a touch beside it.
    pub close: usize,
}

impl Menu<'_> {
    const WIDTH: i16 = 3 * sizes::TOUCH;
    /// What hangs from the bar is touched without a look, at the edge of the screen, so its lines are higher.
    const HANGING: i16 = sizes::ROW;
    /// Between the two groups, with a line in the middle.
    const GAP: i16 = 2 * spacing::S;

    /// Under `tile`, or over it if there is more room.
    pub fn draw(&self, canvas: &mut dyn Canvas, screen: Rect, tile: Rect) {
        let inside = page(screen);
        let (width, height) = self.size(canvas, inside.width, sizes::TOUCH, spacing::L);
        let below = tile.bottom() + spacing::S;
        let y = if below + height <= inside.bottom() { below } else { tile.y - spacing::S - height };
        // In line with what it belongs to, on the side that has room.
        let x = if tile.x + width <= inside.right() { tile.x } else { tile.right() - width };
        self.put(canvas, screen, Rect::new(x.max(inside.x), y, width, height), radii::TILE, spacing::L);
    }

    /// From the left end of the status bar, as if it were a part of it. Its words are in line with what hangs it there.
    pub fn hang(&self, canvas: &mut dyn Canvas, screen: Rect) {
        let (width, height) = self.size(canvas, page(screen).width, Self::HANGING, spacing::L);
        let x = page(screen).x - spacing::S;
        self.put(canvas, screen, Rect { x, width, height, ..screen }, 0, spacing::S);
    }

    fn size(&self, canvas: &mut dyn Canvas, most: i16, row: i16, padding: i16) -> (i16, i16) {
        let widest = self.items.iter().map(|item| canvas.text_width(item, Style::new(Font::Body))).max().unwrap_or(0);
        ((widest + 2 * padding).clamp(Self::WIDTH, most), row * self.items.len() as i16 + self.gap(self.items.len()))
    }

    /// What the lines up to this one are moved down by.
    fn gap(&self, at: usize) -> i16 {
        if self.apart.is_some_and(|apart| apart > 0 && apart <= at) { Self::GAP } else { 0 }
    }

    fn put(&self, canvas: &mut dyn Canvas, screen: Rect, plate: Rect, radius: u8, padding: i16) {
        let (inside, style) = (page(screen), Style::new(Font::Body));
        canvas.lift();
        canvas.raise(plate, radius);
        let high = (plate.height - self.gap(self.items.len())) / self.items.len() as i16;
        for (at, item) in self.items.iter().enumerate() {
            let row = Rect { y: plate.y + at as i16 * high + self.gap(at), height: high, ..plate };
            canvas.touchable(row, self.value + at);
            if self.gap(at) > 0 && self.apart == Some(at) {
                let y = row.y - (Self::GAP + Line::HEIGHT) / 2;
                Line.draw(canvas, Rect::new(row.x + padding, y, row.width - 2 * padding, Line::HEIGHT));
            }
            let height = canvas.text_height(item, style, row.width);
            let y = row.y + (row.height - height) / 2;
            canvas.text(Rect::new(row.x + padding, y, row.width - 2 * padding, height), item, style);
        }
        let top = Rect { height: plate.y - spacing::S - inside.y, ..inside };
        let y = plate.bottom() + spacing::S;
        for rest in [top, Rect { y, height: inside.bottom() - y, ..inside }] {
            if rest.height >= sizes::TOUCH {
                canvas.touchable(rest, self.close);
            }
        }
    }
}
