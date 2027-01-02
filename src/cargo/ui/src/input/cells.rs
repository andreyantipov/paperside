use crate::LINE;
use crate::canvas::{Canvas, Font, Icon, Rect, Style};
use crate::tokens::{sizes, spacing};

/// One thing in a row of cells: an icon above its name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell<'a> {
    pub name: &'a str,
    pub icon: Icon,
    /// It is on, or the one of them that is chosen.
    pub on: bool,
    /// Of a touch on it.
    pub value: usize,
}

/// What belongs together, as one box of equal cells with a title above it. What is on is black.
pub struct Cells<'a> {
    pub title: &'a str,
    pub cells: &'a [Cell<'a>],
}

impl Cells<'_> {
    const TITLE: i16 = sizes::ICON_M;
    const BOX: i16 = sizes::TOUCH + spacing::M;
    pub const HEIGHT: i16 = Self::TITLE + Self::BOX;

    pub fn draw(&self, canvas: &mut dyn Canvas, area: Rect) {
        let title = Style::new(Font::Footnote).bold();
        canvas.text(Rect { height: Self::TITLE, ..area }, self.title, title);
        let plate = Rect { y: area.y + Self::TITLE, height: Self::BOX, ..area };
        for (cell, place) in self.cells.iter().zip(plate.columns(self.cells.len() as i16, 0)) {
            canvas.touchable(place, cell.value);
            // Neighbours share the line between them.
            canvas.fill(if cell.on { place } else { Rect { width: LINE.into(), ..place } }, 0);
            let style = Style::new(Font::Footnote).centered();
            let style = if cell.on { style.white() } else { style };
            let height = canvas.text_height(cell.name, style, place.width);
            let y = place.y + (place.height - Icon::SIZE - spacing::XXS - height) / 2;
            canvas.icon(cell.icon, place.x + (place.width - Icon::SIZE) / 2, y, cell.on);
            let words = Rect { y: y + Icon::SIZE + spacing::XXS, height, ..place };
            canvas.text(words, cell.name, style);
        }
        canvas.stroke(plate, LINE, 0);
    }
}
