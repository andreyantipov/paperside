use crate::canvas::{Canvas, Font, Rect, Style};
use crate::navigation::page::page;
use crate::tokens::{radii, sizes, spacing};

/// What can be done with something, beside it. A touch above or below puts it away.
pub struct Menu<'a> {
    pub items: &'a [&'a str],
    /// Of a touch on the first one. The others follow.
    pub value: usize,
    /// Of a touch beside it.
    pub close: usize,
}

impl Menu<'_> {
    const WIDTH: i16 = 3 * sizes::TOUCH;

    /// Under `tile`, or over it if there is more room.
    pub fn draw(&self, canvas: &mut dyn Canvas, screen: Rect, tile: Rect) {
        let inside = page(screen);
        let style = Style::new(Font::Body);
        let widest = self.items.iter().map(|item| canvas.text_width(item, style)).max().unwrap_or(0);
        let width = (widest + 2 * spacing::L).clamp(Self::WIDTH, inside.width);
        let height = sizes::TOUCH * self.items.len() as i16;
        let below = tile.bottom() + spacing::S;
        let y = if below + height <= inside.bottom() { below } else { tile.y - spacing::S - height };
        // In line with what it belongs to, on the side that has room.
        let x = if tile.x + width <= inside.right() { tile.x } else { tile.right() - width };
        let plate = Rect::new(x.max(inside.x), y, width, height);
        canvas.lift();
        canvas.raise(plate, radii::TILE);
        for (at, item) in self.items.iter().enumerate() {
            let row = Rect { y: plate.y + at as i16 * sizes::TOUCH, height: sizes::TOUCH, ..plate };
            canvas.touchable(row, self.value + at);
            let height = canvas.text_height(item, style, row.width);
            let y = row.y + (row.height - height) / 2;
            canvas.text(Rect::new(row.x + spacing::L, y, row.width - 2 * spacing::L, height), item, style);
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
