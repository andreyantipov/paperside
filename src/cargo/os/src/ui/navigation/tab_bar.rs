use crate::canvas::{Canvas, Font, Icon, Rect, Style};
use crate::tokens::{radii, spacing};
use crate::ui::{FOCUS, LINE};

pub struct Tab<Place> {
    pub title: &'static str,
    pub icon: Icon,
    pub place: Place,
}

pub struct TabBar<'a, Place> {
    pub tabs: &'a [Tab<Place>],
    /// The value of a touch on the first tab. The others follow.
    pub value: usize,
    pub focus: Option<usize>,
}

impl<Place> TabBar<'_, Place> {
    pub fn draw(&self, canvas: &mut dyn Canvas, area: Rect) {
        let count = self.tabs.len() as i16;
        let width = (area.width - spacing::S * (count - 1)) / count;
        let style = Style::new(Font::Footnote).centered();
        for (at, Tab { title, icon, .. }) in self.tabs.iter().enumerate() {
            let tab = Rect::new(area.x + at as i16 * (width + spacing::S), area.y, width, area.height);
            let value = self.value + at;
            canvas.touchable(tab, value);
            canvas.stroke(tab, if self.focus == Some(value) { FOCUS } else { LINE }, radii::TILE);
            let height = canvas.text_height(title, style, width);
            let top = tab.y + (tab.height - Icon::SIZE - spacing::XS - height) / 2;
            canvas.icon(*icon, tab.x + (width - Icon::SIZE) / 2, top);
            canvas.text(Rect::new(tab.x, top + Icon::SIZE + spacing::XS, width, height), title, style);
        }
    }
}
