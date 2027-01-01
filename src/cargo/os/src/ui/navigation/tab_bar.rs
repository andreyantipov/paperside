use crate::canvas::{Canvas, Font, Icon, Rect, Style};
use crate::tokens::{radii, sizes, spacing};
use crate::ui::FOCUS;
use crate::ui::input::switch::Switch;

pub enum Tab {
    /// In line with the right edge of the screen, as the switch is with the left one.
    Icon(Icon),
    /// A touch turns something on or off here.
    Switch { title: &'static str, on: bool },
}

impl Tab {
    /// Room for a word beside the switch.
    const WORD: i16 = 2 * Switch::WIDTH;

    const fn width(&self) -> i16 {
        match self {
            Self::Icon(_) => TabBar::HEIGHT,
            Self::Switch { .. } => Switch::WIDTH + spacing::S + Self::WORD,
        }
    }
}

/// The ways out of a screen, from one edge to the other, and between them where one is in it.
pub struct TabBar<'a> {
    pub tabs: &'a [Tab; 2],
    pub note: &'a str,
    /// The value of a touch on the first tab. The other one and the note follow.
    pub value: usize,
    pub focus: Option<usize>,
}

impl TabBar<'_> {
    pub const HEIGHT: i16 = sizes::TOUCH;

    pub fn draw(&self, canvas: &mut dyn Canvas, area: Rect) {
        let style = Style::new(Font::Footnote);
        let [first, last] = self.tabs.each_ref().map(Tab::width);
        for (at, (tab, x, width)) in
            [(&self.tabs[0], area.x, first), (&self.tabs[1], area.right() - last, last)].into_iter().enumerate()
        {
            let place = Rect::new(x, area.y, width, area.height);
            let value = self.value + at;
            canvas.touchable(place, value);
            if self.focus == Some(value) {
                canvas.stroke(place.inset(-spacing::XS), FOCUS, radii::TILE);
            }
            let top = place.y + (place.height - Icon::SIZE) / 2;
            match tab {
                Tab::Icon(icon) => canvas.icon(*icon, place.right() - Icon::SIZE, top),
                Tab::Switch { title, on } => {
                    Switch { on: *on }.draw(canvas, place.x, top);
                    let height = canvas.text_height(title, style, Tab::WORD);
                    let y = place.y + (place.height - height) / 2;
                    canvas.text(Rect::new(place.right() - Tab::WORD, y, Tab::WORD, height), title, style);
                }
            }
        }
        if !self.note.is_empty() {
            let style = style.centered();
            let left = area.x + first + spacing::S;
            let middle = Rect::new(left, area.y, area.right() - last - spacing::S - left, area.height);
            canvas.touchable(middle, self.value + self.tabs.len());
            let height = canvas.text_height(self.note, style, middle.width);
            canvas.text(Rect { y: middle.y + (middle.height - height) / 2, height, ..middle }, self.note, style);
        }
    }
}
