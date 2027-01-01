use std::ops::Range;

use crate::app::Input;
use crate::navigation::window::{Label, NEXT};

/// Many things on few pages: which page is shown, and which of them the buttons are on. Every list is moved through
/// here, so it feels the same in every app.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rows {
    count: usize,
    /// How many fit on the first page, which can have something else on it as well, and on every other.
    first: usize,
    most: usize,
    page: usize,
    /// Touch needs none, so there is none before a button is pressed.
    cursor: Option<usize>,
}

/// What an input has done to them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Moved {
    /// It is not for them.
    No,
    /// There is nothing in this direction.
    Stays,
    /// Another page, or the buttons are on something else.
    Yes,
    /// This one was chosen with the buttons.
    Chosen(usize),
}

impl Rows {
    pub const fn new(count: usize, first: usize, most: usize) -> Self {
        Self { count, first, most, page: 0, cursor: None }
    }

    /// The same page, or the last one if there are fewer by now.
    pub fn at(self, page: usize) -> Self {
        Self { page: page.min(self.pages() - 1), ..self }
    }

    pub const fn count(&self) -> usize {
        self.count
    }

    pub const fn page(&self) -> usize {
        self.page
    }

    pub const fn cursor(&self) -> Option<usize> {
        self.cursor
    }

    pub fn pages(&self) -> usize {
        self.page_of(self.count.saturating_sub(1)) + 1
    }

    const fn page_of(&self, at: usize) -> usize {
        if at < self.first { 0 } else { 1 + (at - self.first) / self.most }
    }

    /// Those on the page that is shown.
    pub fn shown(&self) -> Range<usize> {
        let end = self.first + self.page * self.most;
        let start = if self.page == 0 { 0 } else { end - self.most };
        start.min(self.count)..end.min(self.count)
    }

    /// For the window: which page this is, if there are several.
    pub fn label(&self) -> Option<Label> {
        Label::page(self.page, self.pages())
    }

    pub fn input(&mut self, input: Input) -> Moved {
        let (pages, count) = (self.pages(), self.count);
        match input {
            Input::Turn { forward: true } if self.page + 1 < pages => self.page += 1,
            Input::Turn { forward: false } if self.page > 0 => self.page -= 1,
            Input::Turn { .. } => return Moved::Stays,
            Input::Tap(NEXT) => self.page = (self.page + 1) % pages,
            Input::Confirm => return self.cursor.map_or(Moved::Stays, Moved::Chosen),
            Input::Next | Input::Previous if count == 0 => return Moved::Stays,
            Input::Next | Input::Previous => {
                // The buttons begin with what is on the screen, not with a page that is far away.
                let at = match (self.cursor, input) {
                    (Some(at), Input::Next) => (at + 1) % count,
                    (Some(at), _) => (at + count - 1) % count,
                    (None, Input::Next) => self.shown().start,
                    (None, _) => count - 1,
                };
                self.cursor = Some(at);
                self.page = self.page_of(at);
                return Moved::Yes;
            }
            _ => return Moved::No,
        }
        self.cursor = None;
        Moved::Yes
    }
}
