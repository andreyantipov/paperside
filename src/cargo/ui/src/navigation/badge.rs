use crate::LINE;
use crate::app::Badge;
use crate::canvas::{Canvas, Font, Rect, Style};
use crate::tokens::{sizes, spacing};

const HEIGHT: i16 = sizes::ICON_M;
const MOST: u16 = 99;

/// On the corner of the icon of an app, or across it.
pub(super) fn draw(badge: Badge, canvas: &mut dyn Canvas, tile: Rect) {
    let round = (HEIGHT / 2) as u8;
    match badge {
        Badge::None => {}
        Badge::Dot => {
            const DOT: i16 = spacing::M;
            canvas.fill(Rect::new(tile.right() - spacing::XS - DOT, tile.y + spacing::XS, DOT, DOT), (DOT / 2) as u8);
        }
        Badge::Count(count) => {
            let text = if count > MOST { format!("{MOST}+") } else { count.to_string() };
            let style = Style::new(Font::Footnote).bold().centered();
            let width = (canvas.text_width(&text, style) + 2 * spacing::XS).max(HEIGHT);
            let place = Rect::new(tile.right() + spacing::XS - width, tile.y - spacing::XS, width, HEIGHT);
            canvas.clear(place, round);
            canvas.stroke(place, 2 * LINE, round);
            let height = canvas.text_height(&text, style, width);
            canvas.text(Rect { y: place.y + (HEIGHT - height) / 2, height, ..place }, &text, style);
        }
        Badge::Off => {
            // From one corner to the other, with paper beside it so that the icon does not hide it.
            let area = tile.inset(spacing::M);
            for at in 0..area.width {
                canvas.clear(Rect::new(area.x + at, area.bottom() - at, 2, 2), 0);
            }
            for at in 0..area.width {
                canvas.fill(Rect::new(area.x + at, area.bottom() - at - 2, 2, 2), 0);
            }
        }
    }
}
