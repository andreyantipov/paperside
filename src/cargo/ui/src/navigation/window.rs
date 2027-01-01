use std::borrow::Cow;

use crate::app::{BACK, Input};
use crate::canvas::{Canvas, Font, Icon, Rect, Style};
use crate::navigation::page::page;
use crate::tokens::{sizes, spacing};

/// What every app is for the system. It says what it is and draws what is in it. The frame around that is drawn here,
/// so the step back, the title and the action are the same everywhere, and no app can have its own.
pub trait Content {
    fn window(&self) -> Window;
    fn draw(&self, canvas: &mut dyn Canvas, area: Rect);
    /// What lies over all of it, such as a menu.
    fn draw_over(&self, _canvas: &mut dyn Canvas, _screen: Rect) {}
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Window {
    pub title: Cow<'static, str>,
    /// The one thing that is done here most, and the value of a touch on it.
    pub action: Option<(Icon, usize)>,
    pub label: Option<Label>,
    /// Something lies over it, so nothing of it can be touched.
    pub covered: bool,
}

/// A word before the action.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Label {
    pub text: Cow<'static, str>,
    /// Of a touch on it.
    pub value: usize,
}

/// Of a touch on the number of the page.
pub const NEXT: usize = BACK - 1;

impl Label {
    /// Which page this is, counted from 0. Nothing if it is the only one.
    pub fn page(at: usize, count: usize) -> Option<Self> {
        (count > 1).then(|| Self { text: format!("{} of {count}", at + 1).into(), value: NEXT })
    }
}

/// Draws an app with its frame.
pub fn show(content: &dyn Content, canvas: &mut dyn Canvas, screen: Rect) {
    // How many pages there are can turn out only when they are drawn.
    content.draw(canvas, Window::content(screen));
    content.window().draw(canvas, screen);
    content.draw_over(canvas, screen);
}

impl Window {
    const HEIGHT: i16 = sizes::TOUCH;

    pub fn new(title: impl Into<Cow<'static, str>>) -> Self {
        Self { title: title.into(), action: None, label: None, covered: false }
    }

    /// Where the content goes.
    pub const fn content(screen: Rect) -> Rect {
        let area = page(screen);
        Rect::new(area.x, area.y + Self::HEIGHT, area.width, area.height - Self::HEIGHT)
    }

    /// Where the action is, for a menu that hangs from it.
    pub const fn action_place(screen: Rect) -> Rect {
        let area = page(screen);
        Rect::new(area.right() - sizes::TOUCH, area.y, sizes::TOUCH, Self::HEIGHT)
    }

    fn draw(&self, canvas: &mut dyn Canvas, screen: Rect) {
        let area = Rect { height: Self::HEIGHT, ..page(screen) };
        let middle = |height: i16| area.y + (area.height - height) / 2;
        let touch = |canvas: &mut dyn Canvas, place: Rect, value| {
            if !self.covered {
                canvas.touchable(place, value);
            }
        };
        let mut end = area.right();
        if let Some((icon, value)) = self.action {
            let button = Self::action_place(screen);
            touch(canvas, button, value);
            canvas.icon(icon, button.right() - Icon::SIZE, middle(Icon::SIZE), false);
            end = button.x - spacing::S;
        }
        if let Some(Label { text, value }) = &self.label {
            let style = Style::new(Font::Footnote).at_end();
            let width = (canvas.text_width(text, style) + 2 * spacing::XS).max(sizes::TOUCH);
            let place = Rect { x: end - width, width, ..area };
            touch(canvas, place, *value);
            let height = canvas.text_height(text, style, width);
            canvas.text(Rect { y: middle(height), height, ..place }, text, style);
            end = place.x - spacing::S;
        }
        // The title belongs to the step back, as it does on an iPhone.
        touch(canvas, Rect { width: end - area.x, ..area }, BACK);
        canvas.icon(Icon::Back, area.x, middle(Icon::SIZE), false);
        let style = Style::new(Font::Title).bold();
        let x = area.x + Icon::SIZE;
        let width = end - x;
        let height = canvas.text_height(&self.title, style, width);
        canvas.text(Rect::new(x, middle(height), width, height), &self.title, style);
    }
}

/// The one page of several that is shown, for what is no list, such as a long text. It is turned as a list is.
pub fn turn(input: Input, page: usize, pages: usize) -> Option<usize> {
    match input {
        Input::Turn { forward: true } | Input::Next => Some((page + 1).min(pages - 1)),
        Input::Turn { forward: false } | Input::Previous => Some(page.saturating_sub(1)),
        Input::Tap(NEXT) => Some((page + 1) % pages),
        _ => None,
    }
}
