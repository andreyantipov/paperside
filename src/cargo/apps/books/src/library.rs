//! The book that is being read, and below it all of them as the iPhone lists them, page by page.

use std::ops::Range;
use std::sync::{Mutex, MutexGuard, PoisonError};

use paperside_ui::app::Input;
use paperside_ui::canvas::{Canvas, Font, Icon, Rect, Style};
use paperside_ui::input::button::Button;
use paperside_ui::layout::{book_row::BookRow, cover::Cover, heading::Heading, line::Line, notice::Notice};
use paperside_ui::navigation::page::page;
use paperside_ui::status::progress::Progress;
use paperside_ui::tokens::{sizes, spacing};

const COVER: i16 = 32 * spacing::XS;
/// What a touch means. The books follow.
const CONNECT: usize = 0;
const VIEW: usize = 1;
/// The one after it, which is the number of the page.
const NUMBER: usize = 2;
const BOOK: usize = 3;

/// How the library is listed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum View {
    #[default]
    Covers,
    /// More books on a page, without covers.
    List,
}

impl View {
    /// How many books a page lists, and the first one if the book that is being read is above them.
    const fn rows(self) -> (usize, usize) {
        match self {
            Self::Covers => (8, 5),
            Self::List => (12, 8),
        }
    }
    const fn height(self) -> i16 {
        match self {
            Self::Covers => BookRow::HEIGHT,
            Self::List => BookRow::LOW_HEIGHT,
        }
    }
    const fn gap(self) -> i16 {
        match self {
            Self::Covers => spacing::XS,
            Self::List => 0,
        }
    }
    const fn other(self) -> Self {
        match self {
            Self::Covers => Self::List,
            Self::List => Self::Covers,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Book {
    pub path: String,
    pub title: String,
    pub author: String,
}

impl Book {
    /// A book that says nothing about itself comes with the name of its file as the title.
    pub fn new(path: String, title: String, author: String) -> Self {
        let file = path.rsplit('/').next().unwrap_or_default();
        let name = file.rsplit_once('.').map_or(file, |(name, _)| name);
        let title = if title.is_empty() || title == file { name.into() } else { title };
        Self { path, title, author }
    }
}

/// What the library needs from the device.
pub trait Reader {
    /// The book that was opened last, if it is still there.
    fn latest_book(&mut self) -> Option<Book>;
    /// How many books are on the card.
    fn count_books(&mut self) -> usize;
    /// The books of the library from this row on, by title, until `each` returns `false`.
    fn library_books(&mut self, row: usize, each: &mut dyn FnMut(Book) -> bool);
    /// Looks through the card once after each start, since it can come from a computer. Returns whether anything is
    /// different from what the library knew.
    fn check_library(&mut self) -> bool;
    /// How much of the book is read, in percent.
    fn progress(&mut self, path: &str) -> Option<u8>;
    /// The image of a cover, if it is already on the card.
    fn find_cover(&mut self, path: &str, height: i16) -> Option<String>;
    /// Makes the image from the book, which can take seconds.
    fn make_cover(&mut self, path: &str, height: i16) -> Option<String>;

    /// It stays as it is when Picco is turned off.
    fn view(&mut self) -> View;
    fn set_view(&mut self, view: View);

    fn open_book(&mut self, path: &str);
    fn connect_phone(&mut self);
    /// Back to the desktop.
    fn close(&mut self);
}

struct Shown {
    book: Book,
    /// How much of it is read, in percent.
    progress: Option<u8>,
    /// Of its cover.
    height: i16,
    cover: Option<String>,
}

struct State {
    view: View,
    /// It is above the list, and in it as well. Everything that can be chosen is counted from here.
    latest: Option<Book>,
    /// How many books there are in the list. It is only read for the page that is shown: a card can have thousands.
    count: usize,
    page: usize,
    shown: Vec<Shown>,
    next_cover: usize,
    checked: bool,
    /// The book that the buttons are on. Touch needs no cursor, so there is none before a button is pressed.
    cursor: Option<usize>,
}

/// Input and drawing come from different tasks. No lock is held while the device works.
pub struct Library {
    state: Mutex<State>,
}

impl Library {
    pub fn new(reader: &mut dyn Reader) -> Self {
        Self { state: Mutex::new(State::new(0, false, reader)) }
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn change_view(&self, reader: &mut dyn Reader) -> bool {
        let (view, checked) = {
            let state = self.state();
            (state.view.other(), state.checked)
        };
        reader.set_view(view);
        let new = State::new(0, checked, reader);
        *self.state() = new;
        true
    }

    fn go(&self, page: usize, cursor: Option<usize>, reader: &mut dyn Reader) -> bool {
        let next = {
            let state = self.state();
            (page != state.page).then(|| (state.view, state.latest.clone()))
        };
        let shown = next.map(|(view, latest)| load(view, page, latest, reader));
        let mut state = self.state();
        if let Some(shown) = shown {
            (state.page, state.shown, state.next_cover) = (page, shown, 0);
        }
        state.cursor = cursor;
        true
    }

    /// Returns whether the screen must be drawn again.
    pub fn input(&self, input: Input, reader: &mut dyn Reader) -> bool {
        let (page, cursor, count, pages) = {
            let state = self.state();
            (state.page, state.cursor, state.choices(), state.pages())
        };
        let chosen = match input {
            Input::Turn { forward: true } => return page + 1 < pages && self.go(page + 1, None, reader),
            Input::Turn { forward: false } => return page > 0 && self.go(page - 1, None, reader),
            Input::Next | Input::Previous => {
                if count == 0 {
                    return false;
                }
                // The buttons begin with what is on the screen, not with a page that is far away.
                let at = match (cursor, input) {
                    (Some(at), Input::Next) => (at + 1) % count,
                    (Some(at), _) => (at + count - 1) % count,
                    (None, Input::Next) => self.state().first_of(page),
                    (None, _) => count - 1,
                };
                let page = self.state().page_of(at);
                return self.go(page, Some(at), reader);
            }
            Input::Tap(CONNECT) => {
                reader.connect_phone();
                return false;
            }
            Input::Tap(VIEW) => return self.change_view(reader),
            Input::Tap(NUMBER) => return self.go((page + 1) % pages, None, reader),
            Input::Tap(value) => Some(value - BOOK),
            Input::Hold(_) | Input::Action(_) | Input::Changed => None,
            Input::Confirm => cursor,
            Input::Back if page > 0 => return self.go(0, None, reader),
            Input::Back => {
                reader.close();
                return false;
            }
        };
        let Some(chosen) = chosen else { return false };
        let book = {
            let state = self.state();
            let book = chosen.checked_sub(state.first_of(page)).and_then(|slot| state.shown.get(slot));
            book.map(|shown| shown.book.path.clone())
        };
        if let Some(path) = book {
            reader.open_book(&path);
        }
        false
    }

    /// Makes at most one missing cover, so that a touch never waits for long. The list itself is
    /// on the screen before any of them. Returns whether the screen must be drawn again.
    pub fn idle(&self, reader: &mut dyn Reader) -> bool {
        loop {
            let mut state = self.state();
            let slot = state.next_cover;
            let Some(shown) = state.shown.get(slot) else {
                let checked = std::mem::replace(&mut state.checked, true);
                let page = state.page;
                drop(state);
                if checked || !reader.check_library() {
                    return false;
                }
                let new = State::new(page, true, reader);
                *self.state() = new;
                return true;
            };
            let height = shown.height;
            let wants = shown.cover.is_none() && height != BookRow::LOW_HEIGHT;
            let path = wants.then(|| shown.book.path.clone());
            state.next_cover += 1;
            drop(state);
            if let Some(cover) = path.and_then(|path| reader.make_cover(&path, height)) {
                self.state().shown[slot].cover = Some(cover);
                return true;
            }
        }
    }

    pub fn draw(&self, canvas: &mut dyn Canvas, screen: Rect) {
        let area = page(screen);
        let state = self.state();
        if state.shown.is_empty() {
            let button = Rect { y: area.bottom() - sizes::TOUCH, height: sizes::TOUCH, ..area };
            Button { title: "Connect a Phone", value: CONNECT }.draw(canvas, button);
            let space = Rect { height: button.y - area.y, ..area };
            Notice { title: "No books yet", text: "The first one comes from your phone" }.draw(canvas, space);
            return;
        }
        let first = state.first_of(state.page);
        let has_shelf = state.page == 0 && state.latest.is_some();
        // What a touch makes of it.
        let icon = if state.view == View::Covers { Icon::List } else { Icon::Covers };
        let heading =
            Heading { title: "Library", page: state.page, pages: state.pages(), icon: Some(icon), value: VIEW };
        let mut y = area.y;
        if !has_shelf {
            heading.draw(canvas, Rect { height: Heading::HEIGHT, ..area });
            y += Heading::HEIGHT;
        }
        for (slot, shown) in state.shown.iter().enumerate() {
            let Shown { book, progress, height, cover } = shown;
            let place = Rect::new(area.x, y, area.width, *height);
            let (image, focus) = (cover.as_deref(), state.cursor == Some(first + slot));
            canvas.touchable(place, BOOK + first + slot);
            if slot == 0 && has_shelf {
                let image = Cover { title: &book.title, image, slot, focus };
                image.draw(canvas, Rect { width: Cover::width(COVER), ..place });
                let left = place.x + Cover::width(COVER) + spacing::L;
                draw_latest(shown, canvas, Rect::new(left, y, place.right() - left, COVER));
                y = place.bottom() + spacing::M;
                if state.count > 0 {
                    Line.draw(canvas, Rect { y, ..area });
                    heading.draw(canvas, Rect { y, height: Heading::HEIGHT, ..area });
                    y += Heading::HEIGHT;
                }
            } else {
                BookRow { title: &book.title, author: &book.author, progress: *progress, image, slot, focus }
                    .draw(canvas, place);
                y = place.bottom() + state.view.gap();
            }
        }
    }
}

/// The book above the list, if there is one, and those of the page.
fn load(view: View, page: usize, latest: Option<Book>, reader: &mut dyn Reader) -> Vec<Shown> {
    let rows = rows_of(view, page, latest.is_some());
    let (first, most) = (rows.start, rows.len());
    let mut books: Vec<(Book, i16)> = latest.filter(|_| page == 0).map(|book| (book, COVER)).into_iter().collect();
    let mut left = most;
    reader.library_books(first, &mut |book| {
        books.push((book, view.height()));
        left -= 1;
        left > 0
    });
    let known = |(book, height): (Book, i16)| Shown {
        progress: reader.progress(&book.path),
        cover: if height == BookRow::LOW_HEIGHT { None } else { reader.find_cover(&book.path, height) },
        book,
        height,
    };
    books.into_iter().map(known).collect()
}

/// Which rows of the library a page shows.
const fn rows_of(view: View, page: usize, has_latest: bool) -> Range<usize> {
    let (most, below_latest) = view.rows();
    let first_page = if has_latest { below_latest } else { most };
    if page == 0 { 0..first_page } else { first_page + (page - 1) * most..first_page + page * most }
}

impl State {
    fn new(page: usize, checked: bool, reader: &mut dyn Reader) -> Self {
        let (view, latest, count) = (reader.view(), reader.latest_book(), reader.count_books());
        let mut state = Self { view, latest, count, page: 0, shown: Vec::new(), next_cover: 0, checked, cursor: None };
        state.page = page.min(state.pages() - 1);
        state.shown = load(view, state.page, state.latest.clone(), reader);
        state
    }

    /// The book above the list, and all that are in it.
    fn choices(&self) -> usize {
        self.above() + self.count
    }

    fn above(&self) -> usize {
        usize::from(self.latest.is_some())
    }

    fn pages(&self) -> usize {
        self.page_of(self.choices().saturating_sub(1)) + 1
    }

    fn page_of(&self, choice: usize) -> usize {
        let row = choice.saturating_sub(self.above());
        let first_page = rows_of(self.view, 0, self.latest.is_some()).end;
        if row < first_page { 0 } else { 1 + (row - first_page) / self.view.rows().0 }
    }

    fn first_of(&self, page: usize) -> usize {
        if page == 0 { 0 } else { self.above() + rows_of(self.view, page, self.latest.is_some()).start }
    }
}

/// What is known of the book that is being read, beside its cover.
fn draw_latest(shown: &Shown, canvas: &mut dyn Canvas, area: Rect) {
    let Shown { book, progress, .. } = shown;
    let footnote = Style::new(Font::Footnote);
    let y = canvas.paragraph(area.x, area.y, area.width, &book.title, Style::new(Font::Title).bold().lines(3));
    if !book.author.is_empty() {
        canvas.paragraph(area.x, y + spacing::XS, area.width, &book.author, footnote);
    }
    if let Some(value) = *progress {
        let label = format!("{value}%");
        let bar = Rect::new(area.x, area.bottom() - Progress::HEIGHT, area.width, Progress::HEIGHT);
        let height = canvas.text_height(&label, footnote, area.width);
        canvas.text(Rect::new(area.x, bar.y - spacing::XS - height, area.width, height), &label, footnote);
        Progress { value }.draw(canvas, bar);
    }
}
