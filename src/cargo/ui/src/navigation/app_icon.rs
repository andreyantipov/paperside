use super::badge;
use crate::FOCUS;
use crate::app::App;
use crate::canvas::{Canvas, Font, Icon, Rect, Style};
use crate::tokens::{radii, sizes, spacing};

/// An app on the desktop: what it looks like and what it is called.
pub struct AppIcon<'a> {
    pub app: &'a App,
    /// Of a touch on it. Without one, something lies over it.
    pub value: Option<usize>,
    pub focus: bool,
}

impl AppIcon<'_> {
    pub const HEIGHT: i16 = Self::TILE + spacing::S + Self::NAME;
    pub const TILE: i16 = sizes::ROW;
    /// How many stand next to each other.
    pub const COLUMNS: usize = 4;
    const NAME: i16 = sizes::ICON;

    /// From one to the next. The first and the last one of a row stand at the margins, as everything on every other
    /// screen.
    pub const fn step(width: i16) -> i16 {
        (width - Self::TILE) / (Self::COLUMNS as i16 - 1)
    }

    /// In the middle of the width of `area`.
    pub fn draw(&self, canvas: &mut dyn Canvas, area: Rect) {
        let name = &self.app.name;
        let middle = area.x + area.width / 2;
        let tile = Rect::new(middle - Self::TILE / 2, area.y, Self::TILE, Self::TILE);
        let around = tile.inset(-spacing::XS);
        if let Some(value) = self.value {
            canvas.holdable(Rect { height: Self::HEIGHT + spacing::XS, ..around }, value);
        }
        canvas.raise(tile, radii::TILE);
        draw_face(self.app, canvas, tile);
        if self.focus {
            canvas.stroke(around, FOCUS, radii::TILE + spacing::XS as u8);
        }
        // The name is as wide as what shows the focus, and stands on paper of its own, since there are dots behind it.
        // That paper has no outline, and among the dots only square corners look clean.
        let style = Style::new(Font::Footnote).centered();
        let width = canvas.text_width(name, style).min(around.width);
        let height = canvas.text_height(name, style, width);
        let y = tile.bottom() + spacing::S;
        let text = Rect::new(middle - width / 2, y + (Self::NAME - height) / 2, width, height);
        canvas.clear(Rect::new(text.x - spacing::XS, y, width + 2 * spacing::XS, Self::NAME), 0);
        canvas.text(text, name, style);
    }
}

const WEEKDAYS: [&str; 7] = ["MON", "TUE", "WED", "THU", "FRI", "SAT", "SUN"];

/// What is on the plate of an app, wherever that is: its icon or today, and what its badge says.
pub(super) fn draw_face(app: &App, canvas: &mut dyn Canvas, tile: Rect) {
    const EDGE: i16 = 2;
    if let Some(date) = app.today {
        let small = Style::new(Font::Footnote).bold().centered().white();
        let word = WEEKDAYS[usize::from(date.weekday())];
        let high = canvas.text_height(word, small, tile.width);
        // Only its upper corners are round.
        canvas.fill(Rect { height: high + spacing::M, ..tile }, radii::TILE);
        canvas.clear(Rect::new(tile.x + EDGE, tile.y + high, tile.width - 2 * EDGE, spacing::M), 0);
        canvas.text(Rect { height: high, ..tile }, word, small);
        let (number, large) = (date.day.to_string(), Style::new(Font::Large).bold().centered());
        let (height, rest) = (canvas.text_height(&number, large, tile.width), tile.height - high - EDGE);
        canvas.text(Rect { y: tile.y + high + (rest - height) / 2, height, ..tile }, &number, large);
    } else {
        let inset = (tile.width - Icon::SIZE) / 2;
        canvas.image(&app.icon, tile.x + inset, tile.y + inset);
    }
    badge::draw(app.badge, canvas, tile);
}
