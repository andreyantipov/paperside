use crate::LINE;
use crate::canvas::{Canvas, Font, Icon, Rect, Style};
use crate::tokens::{radii, sizes, spacing};

/// An icon with its name below it. It is black while it is on.
pub struct Toggle<'a> {
    pub title: &'a str,
    pub icon: Icon,
    pub on: bool,
    /// Of a touch on it.
    pub value: usize,
}

impl Toggle<'_> {
    pub const HEIGHT: i16 = sizes::TOUCH + spacing::XS + sizes::ICON_S;

    pub fn draw(&self, canvas: &mut dyn Canvas, area: Rect) {
        let button = Rect { height: sizes::TOUCH, ..area };
        canvas.touchable(area, self.value);
        if self.on {
            canvas.fill(button, radii::TILE)
        } else {
            canvas.stroke(button, LINE, radii::TILE)
        }
        let (x, y) = (button.x + (button.width - Icon::SIZE) / 2, button.y + (button.height - Icon::SIZE) / 2);
        canvas.icon(self.icon, x, y, self.on);
        let style = Style::new(Font::Footnote).centered();
        canvas.paragraph(area.x, button.bottom() + spacing::XS, area.width, self.title, style);
    }
}
