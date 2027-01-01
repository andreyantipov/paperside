//! The first screen is the library: the book that is being read, then all the others, page by page.

use std::sync::{Mutex, MutexGuard, PoisonError};

use crate::canvas::{Canvas, Font, Icon, Rect, Style};
use crate::tokens::spacing;
use crate::ui::layout::{cover::Cover, notice::Notice};
use crate::ui::navigation::{
    page::page,
    tab_bar::{Tab, TabBar},
};
use crate::ui::status::progress::Progress;

const COLUMNS: usize = 3;
const ROWS: usize = 3;
const COVER: i16 = 32 * spacing::XS;
/// What is known of the book that is being read takes the rest of its row.
const FIRST_PAGE: usize = COLUMNS * (ROWS - 1) + 1;
const PAGE: usize = COLUMNS * ROWS;

const PLACES: [Place; 2] = [Place::Sync, Place::Settings];

/// Whether a phone can reach Picco.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum Sync {
    #[default]
    Off = 0,
    On = 1,
    /// One is there.
    Connected = 2,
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Place {
    /// Where a phone gets the codes to connect.
    Sync = 0,
    Settings = 1,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Input {
    /// A touch of the area with this value.
    Tap(usize),
    /// The page after this one, or before it.
    Turn {
        forward: bool,
    },
    Next,
    Previous,
    Confirm,
    Back,
}

/// What the home screen needs from the device.
pub trait Reader {
    /// Books that were opened, the latest first, with their rows in the library if they are in it.
    fn recent_books(&mut self, each: &mut dyn FnMut(Book, Option<usize>));
    /// How many books are on the card.
    fn count_books(&mut self) -> usize;
    /// The books of the library from this row on, the newest first, until `each` returns `false`.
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

    fn sync(&mut self) -> Sync;
    fn set_sync(&mut self, on: bool);

    fn open_book(&mut self, path: &str);
    fn open_place(&mut self, place: Place);
}

struct Shown {
    book: Book,
    cover: Option<String>,
}

struct State {
    /// These come first. The rest is only read for the page that is shown: a card can have thousands.
    recent: Vec<Book>,
    /// Where they are in the library, in order.
    recent_rows: Vec<usize>,
    count: usize,
    progress: Option<u8>,
    page: usize,
    shown: Vec<Shown>,
    next_cover: usize,
    sync: Sync,
    checked: bool,
    /// The book, tab or note that the buttons are on. Touch needs no cursor, so there is none before a button is pressed.
    cursor: Option<usize>,
}

/// Input and drawing come from different tasks. No lock is held while the device works.
pub struct Home {
    state: Mutex<State>,
}

impl Home {
    pub fn new(reader: &mut dyn Reader) -> Self {
        Self { state: Mutex::new(State::new(0, false, reader)) }
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Returns whether the screen must be drawn again.
    pub fn input(&self, input: Input, reader: &mut dyn Reader) -> bool {
        let (page, cursor, count, pages) = {
            let state = self.state();
            (state.page, state.cursor, state.count, state.pages())
        };
        let stops = count + PLACES.len();
        let chosen = match input {
            Input::Turn { forward: true } => return page + 1 < pages && self.go(page + 1, None, reader),
            Input::Turn { forward: false } => return page > 0 && self.go(page - 1, None, reader),
            Input::Next | Input::Previous => {
                // The buttons begin with what is on the screen, not with a page that is far away.
                let at = match (cursor, input) {
                    (Some(at), Input::Next) => (at + 1) % stops,
                    (Some(at), _) => (at + stops - 1) % stops,
                    (None, Input::Next) if count > 0 => first_of(page),
                    (None, _) => stops - 1,
                };
                let page = if at < count { page_of(at) } else { page };
                return self.go(page, Some(at), reader);
            }
            Input::Tap(value) => Some(value),
            Input::Confirm => cursor,
            // To the first page, and from there into the book that is being read.
            Input::Back if page > 0 => return self.go(0, None, reader),
            Input::Back => (!self.state().recent.is_empty()).then_some(0),
        };
        let Some(chosen) = chosen else { return false };
        if chosen == stops {
            return self.go((page + 1) % pages, None, reader);
        }
        let book = {
            let state = self.state();
            let book = chosen.checked_sub(first_of(page)).and_then(|slot| state.shown.get(slot));
            book.map(|shown| shown.book.path.clone())
        };
        match (book, chosen.checked_sub(count).and_then(|at| PLACES.get(at)).copied()) {
            (_, Some(Place::Sync)) if reader.sync() != Sync::Off => {
                reader.set_sync(false);
                self.state().sync = Sync::Off;
                return true;
            }
            (_, Some(place)) => {
                if place == Place::Sync {
                    reader.set_sync(true);
                }
                reader.open_place(place);
            }
            (Some(path), None) => reader.open_book(&path),
            (None, None) => {}
        }
        false
    }

    fn go(&self, page: usize, cursor: Option<usize>, reader: &mut dyn Reader) -> bool {
        let next = {
            let state = self.state();
            (page != state.page).then(|| (state.recent.clone(), state.recent_rows.clone(), state.count))
        };
        let shown = next.map(|(recent, rows, count)| load(page, &recent, &rows, count, reader));
        let mut state = self.state();
        if let Some(shown) = shown {
            (state.page, state.shown, state.next_cover) = (page, shown, 0);
        }
        state.cursor = cursor;
        true
    }

    /// Makes at most one missing cover, so that a touch never waits for long. The home screen itself
    /// is on the screen before any of them. Returns whether the screen must be drawn again.
    pub fn idle(&self, reader: &mut dyn Reader) -> bool {
        let sync = reader.sync();
        if std::mem::replace(&mut self.state().sync, sync) != sync {
            return true;
        }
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
            let path = shown.cover.is_none().then(|| shown.book.path.clone());
            state.next_cover += 1;
            drop(state);
            if let Some(cover) = path.and_then(|path| reader.make_cover(&path, COVER)) {
                self.state().shown[slot].cover = Some(cover);
                return true;
            }
        }
    }

    pub fn draw(&self, canvas: &mut dyn Canvas, screen: Rect) {
        let state = self.state();
        let area = page(screen);
        let bar = Rect::new(area.x, area.bottom() - TabBar::HEIGHT, area.width, TabBar::HEIGHT);
        let pages = state.pages();
        let note = if pages > 1 { format!("{} of {pages}", state.page + 1) } else { String::new() };
        let title = if state.sync == Sync::Connected { "Connected" } else { "Sync" };
        let tabs = [Tab::Switch { title, on: state.sync != Sync::Off }, Tab::Icon(Icon::Settings)];
        TabBar { tabs: &tabs, note: &note, value: state.count, focus: state.cursor }.draw(canvas, bar);
        if state.shown.is_empty() {
            let space = Rect { height: bar.y - area.y, ..area };
            Notice { title: "No books yet", text: "Turn on Sync and add the first one with your phone" }
                .draw(canvas, space);
            return;
        }
        let first = first_of(state.page);
        for (slot, shown) in state.shown.iter().enumerate() {
            // The first book has its row for itself.
            let place = if state.page == 0 && slot > 0 { slot + COLUMNS - 1 } else { slot };
            let width = Cover::width(COVER);
            let step = ((area.width - width) / (COLUMNS as i16 - 1), COVER + spacing::L);
            let (column, row) = ((place % COLUMNS) as i16, (place / COLUMNS) as i16);
            let cover = Rect::new(area.x + step.0 * column, area.y + step.1 * row, width, COVER);
            let touch = if state.page == 0 && slot == 0 { Rect { width: area.width, ..cover } } else { cover };
            canvas.touchable(touch, first + slot);
            let Shown { book, cover: image } = shown;
            let focus = state.cursor == Some(first + slot);
            Cover { title: &book.title, image: image.as_deref(), slot, focus }.draw(canvas, cover);
        }
        if state.page == 0 {
            let left = area.x + Cover::width(COVER) + spacing::L;
            state.draw_first(canvas, Rect::new(left, area.y, area.right() - left, COVER));
        }
    }
}

const fn page_of(at: usize) -> usize {
    if at < FIRST_PAGE { 0 } else { 1 + (at - FIRST_PAGE) / PAGE }
}

const fn first_of(page: usize) -> usize {
    if page == 0 { 0 } else { FIRST_PAGE + (page - 1) * PAGE }
}

/// The books of a page. What came first is not repeated.
fn load(page: usize, recent: &[Book], recent_rows: &[usize], count: usize, reader: &mut dyn Reader) -> Vec<Shown> {
    let (first, end) = (first_of(page), first_of(page + 1).min(count));
    let mut books: Vec<Book> = recent.iter().take(end).skip(first).cloned().collect();
    let wanted = end.saturating_sub(first);
    if books.len() < wanted {
        let mut row = (first + books.len()) - recent.len();
        for known in recent_rows {
            row += usize::from(*known <= row);
        }
        let mut at = row;
        reader.library_books(row, &mut |book| {
            if !recent_rows.contains(&at) {
                books.push(book);
            }
            at += 1;
            books.len() < wanted
        });
    }
    let cover = |book: Book| Shown { cover: reader.find_cover(&book.path, COVER), book };
    books.into_iter().map(cover).collect()
}

impl State {
    fn new(page: usize, checked: bool, reader: &mut dyn Reader) -> Self {
        let (mut recent, mut recent_rows) = (Vec::new(), Vec::new());
        reader.recent_books(&mut |book, row| {
            recent.push(book);
            recent_rows.extend(row);
        });
        recent_rows.sort_unstable();
        let progress = recent.first().and_then(|book: &Book| reader.progress(&book.path));
        let count = recent.len() + reader.count_books().saturating_sub(recent_rows.len());
        let page = page.min(page_of(count.saturating_sub(1)));
        let shown = load(page, &recent, &recent_rows, count, reader);
        let sync = reader.sync();
        Self { recent, recent_rows, count, progress, page, shown, next_cover: 0, sync, checked, cursor: None }
    }

    fn pages(&self) -> usize {
        page_of(self.count.saturating_sub(1)) + 1
    }

    fn draw_first(&self, canvas: &mut dyn Canvas, area: Rect) {
        let Some(Shown { book, .. }) = self.shown.first() else { return };
        let footnote = Style::new(Font::Footnote);
        let y = if self.recent.is_empty() {
            canvas.paragraph(area.x, area.y, area.width, "New", footnote) + spacing::XS
        } else {
            area.y
        };
        let y = canvas.paragraph(area.x, y, area.width, &book.title, Style::new(Font::Title).bold().lines(3));
        if !book.author.is_empty() {
            canvas.paragraph(area.x, y + spacing::XS, area.width, &book.author, footnote);
        }
        if let Some(value) = self.progress {
            let label = format!("{value}%");
            let bar = Rect::new(area.x, area.bottom() - Progress::HEIGHT, area.width, Progress::HEIGHT);
            let height = canvas.text_height(&label, footnote, area.width);
            canvas.text(Rect::new(area.x, bar.y - spacing::XS - height, area.width, height), &label, footnote);
            Progress { value }.draw(canvas, bar);
        }
    }
}
