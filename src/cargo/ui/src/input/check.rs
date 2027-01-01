use crate::LINE;
use crate::canvas::{Canvas, Font, Rect, Style};
use crate::tokens::{sizes, spacing};

/// Something to do, with a box before it that is crossed once it is done.
pub struct Check<'a> {
    pub title: &'a str,
    pub on: bool,
    /// Of a touch on it.
    pub value: usize,
    /// Of a touch on its words, if that does something else. That one can be long.
    pub words: Option<usize>,
}

impl Check<'_> {
    const BOX: i16 = sizes::ICON_S;
    const EDGE: u8 = 2;
    const STYLE: Style = Style::new(Font::Body).lines(u8::MAX);

    fn text(width: i16) -> i16 {
        width - Self::BOX - spacing::M
    }

    /// High enough for a finger. Every line more makes it higher by a line, so the gaps between several are the same.
    pub fn height(&self, canvas: &mut dyn Canvas, width: i16) -> i16 {
        let line = canvas.text_height("X", Self::STYLE, width);
        canvas.text_height(self.title, Self::STYLE, Self::text(width)) + sizes::FIELD - line
    }

    pub fn draw(&self, canvas: &mut dyn Canvas, area: Rect) {
        match self.words {
            None => canvas.touchable(area, self.value),
            Some(words) => {
                let left = Rect { width: sizes::TOUCH, ..area };
                canvas.touchable(left, self.value);
                canvas.holdable(Rect { x: left.right(), width: area.width - left.width, ..area }, words);
            }
        }
        let line = canvas.text_height("X", Self::STYLE, area.width);
        let height = canvas.text_height(self.title, Self::STYLE, Self::text(area.width));
        let top = area.y + (area.height - height) / 2;
        let edge = Rect::new(area.x, top + (line - Self::BOX) / 2, Self::BOX, Self::BOX);
        canvas.stroke(edge, Self::EDGE, 0);
        if self.on {
            // From corner to corner, as wide as the edge.
            for at in 0..Self::BOX - 1 {
                let dot = |x| Rect::new(x, edge.y + at, 2 * i16::from(LINE), 2 * i16::from(LINE));
                canvas.fill(dot(edge.x + at), 0);
                canvas.fill(dot(edge.right() - 2 - at), 0);
            }
        }
        let text = Rect::new(area.right() - Self::text(area.width), top, Self::text(area.width), height);
        canvas.text(text, self.title, Self::STYLE);
    }
}
