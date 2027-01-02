use crate::canvas::{Canvas, Font, Icon, Rect, Style};
use crate::input::switch::Switch;
use crate::layout::{line::Line, tick::Tick};
use crate::tokens::{sizes, spacing};

/// How many levels are still told apart. Deeper ones would leave no room for the words.
const LEVELS: u8 = 3;

/// What is at the end of a line, and so what a touch on it does.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum End<'a> {
    #[default]
    Nothing,
    /// It is the chosen one.
    Tick,
    /// It is only read.
    Text(&'a str),
    /// A touch does something here, and this is how it is now.
    Word(&'a str),
    /// It leads on, and says in a word what is there.
    Forward(&'a str),
    Switch(bool),
}

/// A line of a list that can be touched.
#[derive(Clone, Copy, Debug, Default)]
pub struct Row<'a> {
    pub title: &'a str,
    pub icon: Option<Icon>,
    /// How far it is indented.
    pub level: u8,
    pub end: End<'a>,
    /// The buttons are on it.
    pub focus: bool,
    /// Of a touch on it.
    pub value: usize,
    /// A long touch means something else.
    pub holds: bool,
}

impl Row<'_> {
    pub const HEIGHT: i16 = sizes::ROW;

    pub fn draw(&self, canvas: &mut dyn Canvas, area: Rect) {
        let middle = |height: i16| area.y + (area.height - height) / 2;
        let mut x = area.x + i16::from(self.level.min(LEVELS)) * spacing::L;
        if let Some(icon) = self.icon {
            canvas.icon(icon, x, middle(Icon::SIZE), false);
            x += Icon::SIZE + spacing::S;
        }
        let text = Rect { x, width: area.right() - x, ..area };
        Line.draw(canvas, Rect { y: area.bottom() - Line::HEIGHT, ..text });
        if let End::Switch(on) = self.end {
            return Switch { title: self.title, on, value: self.value }.draw(canvas, area);
        }
        if !matches!(self.end, End::Text(_)) {
            if self.holds { canvas.holdable(area, self.value) } else { canvas.touchable(area, self.value) }
        }
        let mut end = area.right();
        let word = match self.end {
            End::Forward(word) => {
                canvas.icon(Icon::Forward, end - Icon::SIZE, middle(Icon::SIZE), false);
                end -= Icon::SIZE;
                word
            }
            End::Text(word) | End::Word(word) => word,
            _ => {
                end -= Tick::WIDTH;
                if self.end == End::Tick {
                    Tick.draw(canvas, end, middle(Tick::HEIGHT));
                }
                ""
            }
        };
        let quiet = Style::new(Font::Footnote).at_end();
        if !word.is_empty() {
            // A long one ends with dots before it takes the room of the title.
            let title = canvas.text_width(self.title, Style::new(Font::Body)).min((end - x) / 2);
            let width = canvas.text_width(word, quiet).min(end - x - title - spacing::M);
            let height = canvas.text_height(word, quiet, width);
            end -= width;
            canvas.text(Rect::new(end, middle(height), width, height), word, quiet);
        }
        let style = Style { bold: self.focus, ..Style::new(Font::Body).lines(2) };
        let width = end - spacing::S - x;
        let height = canvas.text_height(self.title, style, width);
        canvas.text(Rect::new(x, middle(height), width, height), self.title, style);
    }
}
