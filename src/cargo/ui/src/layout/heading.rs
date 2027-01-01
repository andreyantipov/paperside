use crate::canvas::{Canvas, Font, Icon, Rect, Style};
use crate::tokens::{sizes, spacing};

/// Stands above a list. It says which page of it this is, and changes how the list looks.
pub struct Heading<'a> {
    pub title: &'a str,
    /// It is counted from 0.
    pub page: usize,
    pub pages: usize,
    pub icon: Icon,
    /// Of a touch on the icon. The number follows, if there is more than one page.
    pub value: usize,
}

impl Heading<'_> {
    pub const HEIGHT: i16 = sizes::TOUCH;
    /// Room for "100 of 100".
    const NUMBER: i16 = 20 * spacing::XS;

    pub fn draw(&self, canvas: &mut dyn Canvas, area: Rect) {
        let middle = |height: i16| area.y + (area.height - height) / 2;
        let button = Rect { x: area.right() - sizes::TOUCH, width: sizes::TOUCH, ..area };
        canvas.touchable(button, self.value);
        canvas.icon(self.icon, button.right() - Icon::SIZE, middle(Icon::SIZE), false);

        let number = Rect { x: button.x - spacing::S - Self::NUMBER, width: Self::NUMBER, ..area };
        let style = Style::new(Font::Title).bold();
        let left = Rect { width: number.x - spacing::S - area.x, ..area };
        let height = canvas.text_height(self.title, style, left.width);
        canvas.text(Rect { y: middle(height), height, ..left }, self.title, style);
        if self.pages > 1 {
            let (text, style) = (format!("{} of {}", self.page + 1, self.pages), Style::new(Font::Footnote).at_end());
            canvas.touchable(number, self.value + 1);
            let height = canvas.text_height(&text, style, number.width);
            canvas.text(Rect { y: middle(height), height, ..number }, &text, style);
        }
    }
}
