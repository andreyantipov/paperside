use std::borrow::Cow;

use crate::app::{BACK, Input};
use crate::canvas::{Canvas, Font, Icon, Rect, Style};
use crate::navigation::page::page;
use crate::presentation::menu::Item;
use crate::tokens::{sizes, spacing};

/// What every app is for the system. It says what it is and draws what is in it. The frame around that is drawn here,
/// and its menu by the system, so they are the same everywhere, and no app can have its own.
pub trait Content {
    fn window(&self) -> Window;
    fn draw(&self, canvas: &mut dyn Canvas, area: Rect);
    /// What lies over all of it, such as a menu.
    fn draw_over(&self, _canvas: &mut dyn Canvas, _screen: Rect) {}
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Window {
    /// Of the line below the status bar. The name of the app is in the bar already, so its first page needs none.
    pub title: Cow<'static, str>,
    /// Whether the title leads back, as that of every page does that was opened from another one.
    pub leads_back: bool,
    /// The one thing that is done here most, and the value of a touch on it.
    pub action: Option<(Icon, usize)>,
    pub label: Option<Label>,
    /// Something lies over it, so nothing of it can be touched.
    pub covered: bool,
    /// What hangs from the name of the app in the status bar. The system shows it, and the line that is touched comes as
    /// `Input::Menu`.
    pub menu: Vec<Item>,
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
    /// Which page this is, counted from 0. Nothing if it is the only one. Before it is drawn the last page can be one
    /// that is not there, as how many there are is not known yet.
    pub fn page(at: usize, count: usize) -> Option<Self> {
        (count > 1)
            .then(|| Self { text: format!("{} of {count}", at.saturating_add(1).min(count)).into(), value: NEXT })
    }
}

/// Draws an app with its frame.
pub fn show(content: &dyn Content, canvas: &mut dyn Canvas, screen: Rect) {
    let area = content.window().content(screen);
    // How many pages there are can turn out only when they are drawn.
    content.draw(canvas, area);
    let window = content.window();
    window.draw(canvas, screen);
    canvas.menu(&window.menu);
    content.draw_over(canvas, screen);
}

impl Window {
    const HEIGHT: i16 = sizes::TOUCH;

    /// A page that was opened from another one.
    pub fn new(title: impl Into<Cow<'static, str>>) -> Self {
        Self { leads_back: true, ..Self::first(title) }
    }

    /// The page that an app opens with, if it has something to say above what is on it.
    pub fn first(title: impl Into<Cow<'static, str>>) -> Self {
        Self { title: title.into(), ..Self::default() }
    }

    /// Where the content goes.
    pub fn content(&self, screen: Rect) -> Rect {
        let area = page(screen);
        if self.title.is_empty() {
            return area;
        }
        let y = Self::bar(screen).bottom();
        Rect { y, height: area.bottom() - y, ..area }
    }

    /// Of the step back, the title and the action. It follows the status bar at once, as on a phone: the line between
    /// the two is all that they need.
    pub const fn bar(screen: Rect) -> Rect {
        let area = page(screen);
        Rect::new(area.x, screen.y, area.width, Self::HEIGHT)
    }

    /// Where the action is, for a menu that hangs from it.
    pub const fn action_place(screen: Rect) -> Rect {
        let bar = Self::bar(screen);
        Rect { x: bar.right() - sizes::TOUCH, width: sizes::TOUCH, ..bar }
    }

    /// For what has no `Content`, as it lies over a book.
    pub fn draw(&self, canvas: &mut dyn Canvas, screen: Rect) {
        if self.title.is_empty() {
            return;
        }
        let area = Self::bar(screen);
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
            canvas.icon(icon, button.right() - Icon::SIZE + Icon::ROOM, middle(Icon::SIZE), false);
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
        let style = Style::new(Font::Title).bold();
        let mut x = area.x;
        if self.leads_back {
            // The title belongs to the step back, as it does on an iPhone.
            touch(canvas, Rect { width: end - area.x, ..area }, BACK);
            canvas.icon(Icon::Back, area.x, middle(Icon::SIZE), false);
            x += Icon::SIZE;
        }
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
