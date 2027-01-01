use crate::canvas::{Canvas, Font, Icon, Rect, Style};
use crate::tokens::{radii, spacing};
use crate::ui::input::switch::Switch;
use crate::ui::{FOCUS, LINE};

pub enum Look {
    Icon(Icon),
    /// A touch turns something on or off here, and leads nowhere.
    Switch(bool),
}

pub struct Tab {
    pub title: &'static str,
    pub look: Look,
}

pub struct TabBar<'a> {
    pub tabs: &'a [Tab],
    /// The value of a touch on the first tab. The others follow.
    pub value: usize,
    pub focus: Option<usize>,
}

impl TabBar<'_> {
    pub fn draw(&self, canvas: &mut dyn Canvas, area: Rect) {
        let count = self.tabs.len() as i16;
        let width = (area.width - spacing::S * (count - 1)) / count;
        let style = Style::new(Font::Footnote).centered();
        for (at, Tab { title, look }) in self.tabs.iter().enumerate() {
            let tab = Rect::new(area.x + at as i16 * (width + spacing::S), area.y, width, area.height);
            let value = self.value + at;
            canvas.touchable(tab, value);
            canvas.stroke(tab, if self.focus == Some(value) { FOCUS } else { LINE }, radii::TILE);
            let height = canvas.text_height(title, style, width);
            let top = tab.y + (tab.height - Icon::SIZE - spacing::XS - height) / 2;
            match look {
                Look::Icon(icon) => canvas.icon(*icon, tab.x + (width - Icon::SIZE) / 2, top),
                Look::Switch(on) => Switch { on: *on }.draw(canvas, tab.x + (width - Switch::WIDTH) / 2, top),
            }
            canvas.text(Rect::new(tab.x, top + Icon::SIZE + spacing::XS, width, height), title, style);
        }
    }
}
