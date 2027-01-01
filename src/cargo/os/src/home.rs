//! The first screen: the current book, the ones next to it, and the way to everything else.

use std::sync::{Mutex, MutexGuard, PoisonError};

use crate::canvas::{Canvas, Font, Icon, Rect, Style};
use crate::tokens::{sizes, spacing};
use crate::ui::layout::{cover::Cover, notice::Notice};
use crate::ui::navigation::{
    page::page,
    tab_bar::{Look, Tab, TabBar},
};
use crate::ui::status::progress::Progress;

const MAX_BOOKS: usize = 4;
const HERO_HEIGHT: i16 = 45 * spacing::XS;
const SHELF_HEIGHT: i16 = 27 * spacing::XS;

const PLACES: [Place; 4] = [Place::Library, Place::Files, Place::Sync, Place::Settings];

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

fn tab(place: Place, sync: Sync) -> Tab {
    let (title, look) = match place {
        Place::Library => ("Library", Look::Icon(Icon::Library)),
        Place::Files => ("Files", Look::Icon(Icon::Folder)),
        Place::Sync => (if sync == Sync::Connected { "Connected" } else { "Sync" }, Look::Switch(sync != Sync::Off)),
        Place::Settings => ("Settings", Look::Icon(Icon::Settings)),
    };
    Tab { title, look }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Book {
    pub path: String,
    pub title: String,
    pub author: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Place {
    Library = 0,
    Files = 1,
    /// Where a phone gets the codes to connect.
    Sync = 2,
    Settings = 3,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Input {
    /// A touch of the area with this value.
    Tap(usize),
    Next,
    Previous,
    Confirm,
    Back,
}

/// What the home screen needs from the device.
pub trait Reader {
    /// Books that were opened, the latest first, until `each` returns `false`.
    fn recent_books(&mut self, each: &mut dyn FnMut(Book) -> bool);
    /// Every book on the card, the newest first, until `each` returns `false`.
    fn library_books(&mut self, each: &mut dyn FnMut(Book) -> bool);
    /// How much of the book is read, in percent.
    fn progress(&mut self, path: &str) -> Option<u8>;
    /// The image of a cover, if it is already on the card.
    fn find_cover(&mut self, path: &str, height: i16) -> Option<String>;
    /// Makes the image from the book, which can take seconds.
    fn make_cover(&mut self, slot: usize, path: &str, height: i16) -> Option<String>;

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
    books: Vec<Shown>,
    /// Whether the first book was ever opened.
    reading: bool,
    progress: Option<u8>,
    next_cover: usize,
    sync: Sync,
    /// Where the buttons are. Touch needs no cursor, so there is none before a button is pressed.
    cursor: Option<usize>,
}

/// Input and drawing come from different tasks. No lock is held while the device works.
pub struct Home {
    state: Mutex<State>,
}

fn cover_height(slot: usize) -> i16 {
    if slot == 0 { HERO_HEIGHT } else { SHELF_HEIGHT }
}

impl Home {
    pub fn new(reader: &mut dyn Reader) -> Self {
        let mut books: Vec<Book> = Vec::with_capacity(MAX_BOOKS);
        reader.recent_books(&mut |book| {
            books.push(book);
            books.len() < MAX_BOOKS
        });
        let reading = !books.is_empty();
        let progress = books.first().and_then(|book| reader.progress(&book.path));
        // A book that just came from the phone belongs here before it is ever opened.
        if books.len() < MAX_BOOKS {
            reader.library_books(&mut |book| {
                if books.iter().all(|known| known.path != book.path) {
                    books.push(book);
                }
                books.len() < MAX_BOOKS
            });
        }
        let books = books
            .into_iter()
            .enumerate()
            .map(|(slot, book)| Shown { cover: reader.find_cover(&book.path, cover_height(slot)), book })
            .collect();
        let sync = reader.sync();
        Self { state: Mutex::new(State { books, reading, progress, next_cover: 0, sync, cursor: None }) }
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Returns whether the screen must be drawn again.
    pub fn input(&self, input: Input, reader: &mut dyn Reader) -> bool {
        let mut state = self.state();
        let count = state.books.len() + PLACES.len();
        let chosen = match input {
            Input::Next => {
                state.cursor = Some(state.cursor.map_or(0, |at| (at + 1) % count));
                return true;
            }
            Input::Previous => {
                state.cursor = Some(state.cursor.map_or(count - 1, |at| (at + count - 1) % count));
                return true;
            }
            Input::Tap(value) => Some(value),
            Input::Confirm => state.cursor,
            Input::Back => state.reading.then_some(0),
        };
        let Some(chosen) = chosen else { return false };
        let book = state.books.get(chosen).map(|shown| shown.book.path.clone());
        let place = chosen.checked_sub(state.books.len()).and_then(|at| PLACES.get(at)).copied();
        drop(state);
        match (book, place) {
            (Some(path), _) => reader.open_book(&path),
            (None, Some(Place::Sync)) if reader.sync() != Sync::Off => {
                reader.set_sync(false);
                self.state().sync = Sync::Off;
                return true;
            }
            (None, Some(place)) => {
                if place == Place::Sync {
                    reader.set_sync(true);
                }
                reader.open_place(place);
            }
            (None, None) => {}
        }
        false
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
            let Some(shown) = state.books.get(slot) else { return false };
            let path = shown.cover.is_none().then(|| shown.book.path.clone());
            state.next_cover += 1;
            drop(state);
            if let Some(cover) = path.and_then(|path| reader.make_cover(slot, &path, cover_height(slot))) {
                self.state().books[slot].cover = Some(cover);
                return true;
            }
        }
    }

    pub fn draw(&self, canvas: &mut dyn Canvas, screen: Rect) {
        let state = self.state();
        let area = page(screen);
        let tabs = Rect::new(area.x, area.bottom() - sizes::TAB_BAR, area.width, sizes::TAB_BAR);
        let places = PLACES.map(|place| tab(place, state.sync));
        TabBar { tabs: &places, value: state.books.len(), focus: state.cursor }.draw(canvas, tabs);
        if state.books.is_empty() {
            let space = Rect { height: tabs.y - area.y, ..area };
            Notice { title: "No books yet", text: "Turn on Sync and add the first one with your phone" }
                .draw(canvas, space);
            return;
        }
        state.draw_hero(canvas, Rect { height: HERO_HEIGHT, ..area });
        let space = tabs.y - area.y - HERO_HEIGHT;
        let shelf = area.y + HERO_HEIGHT + (space - SHELF_HEIGHT) / 2;
        state.draw_shelf(canvas, Rect::new(area.x, shelf, area.width, SHELF_HEIGHT));
    }
}

impl State {
    fn draw_hero(&self, canvas: &mut dyn Canvas, area: Rect) {
        let book = &self.books[0].book;
        let cover = Rect { width: Cover::width(area.height), ..area };
        canvas.touchable(area, 0);
        self.draw_cover(canvas, cover, 0);

        let footnote = Style::new(Font::Footnote);
        let left = cover.right() + spacing::L;
        let width = area.right() - left;
        let label = if self.reading { "Reading now" } else { "New" };
        let y = canvas.paragraph(left, area.y, width, label, footnote);
        let y = canvas.paragraph(left, y + spacing::S, width, &book.title, Style::new(Font::Title).bold().lines(4));
        if !book.author.is_empty() {
            canvas.paragraph(left, y + spacing::S, width, &book.author, Style::new(Font::Body).lines(2));
        }

        if let Some(value) = self.progress {
            let label = format!("{value}%");
            let bar = Rect::new(left, area.bottom() - Progress::HEIGHT, width, Progress::HEIGHT);
            let height = canvas.text_height(&label, footnote, width);
            canvas.text(Rect::new(left, bar.y - spacing::XS - height, width, height), &label, footnote);
            Progress { value }.draw(canvas, bar);
        }
    }

    fn draw_shelf(&self, canvas: &mut dyn Canvas, area: Rect) {
        const COLUMNS: i16 = MAX_BOOKS as i16 - 1;
        let width = Cover::width(area.height);
        let step = (area.width - width) / (COLUMNS - 1);
        for slot in 1..self.books.len() {
            let cover = Rect::new(area.x + step * (slot as i16 - 1), area.y, width, area.height);
            canvas.touchable(cover, slot);
            self.draw_cover(canvas, cover, slot);
        }
    }

    fn draw_cover(&self, canvas: &mut dyn Canvas, area: Rect, slot: usize) {
        let Shown { book, cover } = &self.books[slot];
        let focus = self.cursor == Some(slot);
        Cover { title: &book.title, image: cover.as_deref(), slot, focus }.draw(canvas, area);
    }
}
