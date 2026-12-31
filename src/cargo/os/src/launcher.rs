//! The first screen: the current book, the ones next to it, and the way to everything else.

use std::sync::{Mutex, MutexGuard, PoisonError};

use crate::canvas::{Canvas, Font, Icon, Rect, Style};

const MAX_BOOKS: usize = 4;
const HERO_HEIGHT: i16 = 264;
const SHELF_HEIGHT: i16 = 156;
const TILE_HEIGHT: i16 = 92;
const TILE_GAP: i16 = 10;
const TILE_RADIUS: u8 = 14;

const TILES: [(Icon, &str, Place); 4] = [
    (Icon::Library, "Library", Place::Library),
    (Icon::Folder, "Files", Place::Files),
    (Icon::Phone, "iPhone", Place::Phone),
    (Icon::Settings, "Settings", Place::Settings),
];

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
    Phone = 2,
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

/// What the launcher needs from the device.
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
    /// Where the buttons are. Touch needs no cursor, so there is none before a button is pressed.
    cursor: Option<usize>,
}

/// Input and drawing come from different tasks. No lock is held while the device works.
pub struct Launcher {
    state: Mutex<State>,
}

fn cover_height(slot: usize) -> i16 {
    if slot == 0 { HERO_HEIGHT } else { SHELF_HEIGHT }
}

impl Launcher {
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
        Self { state: Mutex::new(State { books, reading, progress, next_cover: 0, cursor: None }) }
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Returns whether the screen must be drawn again.
    pub fn input(&self, input: Input, reader: &mut dyn Reader) -> bool {
        let mut state = self.state();
        let count = state.books.len() + TILES.len();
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
        let tile = chosen.checked_sub(state.books.len()).and_then(|at| TILES.get(at));
        drop(state);
        match (book, tile) {
            (Some(path), _) => reader.open_book(&path),
            (None, Some((_, _, place))) => reader.open_place(*place),
            (None, None) => {}
        }
        false
    }

    /// Makes at most one missing cover, so that a touch never waits for long. The launcher itself
    /// is on the screen before any of them. Returns whether the screen must be drawn again.
    pub fn idle(&self, reader: &mut dyn Reader) -> bool {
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

    pub fn draw(&self, canvas: &mut dyn Canvas, area: Rect) {
        let state = self.state();
        let tiles = Rect::new(area.x, area.bottom() - TILE_HEIGHT, area.width, TILE_HEIGHT);
        state.draw_tiles(canvas, tiles);
        if state.books.is_empty() {
            let middle = (area.y + tiles.y) / 2;
            let title = Style::new(Font::Title).bold().centered();
            let hint = Style::new(Font::Body).centered().lines(2);
            canvas.paragraph(area.x, middle - 44, area.width, "No books yet", title);
            canvas.paragraph(area.x, middle + 4, area.width, "Tap iPhone to send the first one", hint);
            return;
        }
        state.draw_hero(canvas, Rect::new(area.x, area.y, area.width, HERO_HEIGHT));
        let space = tiles.y - area.y - HERO_HEIGHT;
        let shelf = area.y + HERO_HEIGHT + (space - SHELF_HEIGHT) / 2;
        state.draw_shelf(canvas, Rect::new(area.x, shelf, area.width, SHELF_HEIGHT));
    }
}

impl State {
    fn draw_hero(&self, canvas: &mut dyn Canvas, area: Rect) {
        let book = &self.books[0].book;
        let cover = Rect::new(area.x, area.y, HERO_HEIGHT * 2 / 3, area.height);
        canvas.touchable(area, 0);
        self.draw_cover(canvas, cover, 0);

        let small = Style::new(Font::Small);
        let left = cover.right() + 20;
        let width = area.right() - left;
        let label = if self.reading { "Reading now" } else { "New" };
        let y = canvas.paragraph(left, area.y, width, label, small);
        let y = canvas.paragraph(left, y + 10, width, &book.title, Style::new(Font::Title).bold().lines(4));
        if !book.author.is_empty() {
            canvas.paragraph(left, y + 8, width, &book.author, Style::new(Font::Body).lines(2));
        }

        if let Some(percent) = self.progress {
            const BAR: i16 = 6;
            let label = format!("{percent}%");
            let bar = Rect::new(left, area.bottom() - BAR, width, BAR);
            let height = canvas.text_height(&label, small, width);
            canvas.text(Rect::new(left, bar.y - height - 6, width, height), &label, small);
            canvas.stroke(bar, 1, BAR as u8 / 2);
            let done = i32::from(width) * i32::from(percent.min(100)) / 100;
            canvas.fill(Rect::new(bar.x, bar.y, BAR.max(done as i16), BAR), BAR as u8 / 2);
        }
    }

    fn draw_shelf(&self, canvas: &mut dyn Canvas, area: Rect) {
        const COLUMNS: i16 = MAX_BOOKS as i16 - 1;
        let width = area.height * 2 / 3;
        let step = (area.width - width) / (COLUMNS - 1);
        for slot in 1..self.books.len() {
            let cover = Rect::new(area.x + step * (slot as i16 - 1), area.y, width, area.height);
            canvas.touchable(cover, slot);
            self.draw_cover(canvas, cover, slot);
        }
    }

    fn draw_cover(&self, canvas: &mut dyn Canvas, area: Rect, slot: usize) {
        let Shown { book, cover } = &self.books[slot];
        if !cover.as_ref().is_some_and(|path| canvas.cover(slot, path, area)) {
            let title = Style::new(Font::Small).centered().lines(5);
            let inside = area.inset(8);
            let height = canvas.text_height(&book.title, title, inside.width).min(inside.height);
            let y = inside.y + (inside.height - height) / 2;
            canvas.text(Rect::new(inside.x, y, inside.width, height), &book.title, title);
        }
        canvas.stroke(area, 1, 0);
        if self.cursor == Some(slot) {
            canvas.stroke(area.inset(-6), 3, 6);
        }
    }

    fn draw_tiles(&self, canvas: &mut dyn Canvas, area: Rect) {
        let count = TILES.len() as i16;
        let width = (area.width - TILE_GAP * (count - 1)) / count;
        let label = Style::new(Font::Small).centered();
        for (at, (icon, name, _)) in TILES.iter().enumerate() {
            let tile = Rect::new(area.x + at as i16 * (width + TILE_GAP), area.y, width, area.height);
            let value = self.books.len() + at;
            canvas.touchable(tile, value);
            canvas.stroke(tile, if self.cursor == Some(value) { 3 } else { 1 }, TILE_RADIUS);
            let height = canvas.text_height(name, label, width);
            let top = tile.y + (tile.height - Icon::SIZE - 8 - height) / 2;
            canvas.icon(*icon, tile.x + (width - Icon::SIZE) / 2, top);
            canvas.text(Rect::new(tile.x, top + Icon::SIZE + 8, width, height), name, label);
        }
    }
}
