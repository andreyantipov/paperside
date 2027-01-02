//! The book that is being read, and below it all others as the iPhone lists them, page by page.

use std::sync::{Mutex, MutexGuard, PoisonError};

use paperside_ui::app::Input;
use paperside_ui::canvas::{Canvas, Font, Rect, Style};
use paperside_ui::collection::options::{Answer, Deed, Options};
use paperside_ui::collection::rows::{Moved, Rows};
use paperside_ui::input::button::Button;
use paperside_ui::layout::{book_row::BookRow, cover::Cover, heading::Heading, line::Line, notice::Notice};
use paperside_ui::navigation::window::{Content, Window};
use paperside_ui::presentation::menu::Item;
use paperside_ui::status::progress::Progress;
use paperside_ui::tokens::{sizes, spacing};

const COVER: i16 = 32 * spacing::XS;
/// What a touch means. The books follow.
const CONNECT: usize = 0;
const BOOK: usize = 1;

/// What can be done with a book.
const START_OVER: Deed<'_> = Deed::new("Start Over");
const DELETE: Deed<'_> = Deed::asks("Delete", "Delete this book?", "Your phone deletes it as well");

/// How the library is listed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum View {
    #[default]
    Covers,
    /// More books on a page, without covers.
    List,
}

impl View {
    /// In the order of the menu.
    const ALL: [(Self, &str); 2] = [(Self::Covers, "Covers"), (Self::List, "List")];

    /// How many books a page lists, and the first one if the book that is being read is above them.
    const fn rows(self) -> (usize, usize) {
        match self {
            Self::Covers => (7, 5),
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
            Self::Covers => spacing::M,
            Self::List => 0,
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
    /// Where this book is in the library.
    fn row_of(&mut self, path: &str) -> Option<usize>;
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

    /// It opens at its beginning again.
    fn start_over(&mut self, path: &str);
    fn delete_book(&mut self, path: &str);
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

#[derive(Clone)]
struct Latest {
    book: Book,
    /// Where it is among the others, which leave it out.
    row: Option<usize>,
}

struct State {
    view: View,
    /// It is above the list. Everything that can be chosen is counted from here.
    latest: Option<Latest>,
    /// The book above the list, and the others in it. They are only read for the page that is shown: a card can have
    /// thousands.
    rows: Rows,
    shown: Vec<Shown>,
    next_cover: usize,
    checked: bool,
    /// The book with this place on the page, and what can be done with it.
    menu: Option<(usize, Options)>,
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

    fn change_view(&self, view: View, reader: &mut dyn Reader) -> bool {
        let checked = self.state().checked;
        reader.set_view(view);
        let new = State::new(0, checked, reader);
        *self.state() = new;
        true
    }

    fn go(&self, rows: Rows, reader: &mut dyn Reader) -> bool {
        let next = {
            let state = self.state();
            (rows.page() != state.rows.page()).then(|| (state.view, state.latest.clone()))
        };
        let shown = next.map(|(view, latest)| load(view, rows, latest, reader));
        let mut state = self.state();
        if let Some(shown) = shown {
            (state.shown, state.next_cover) = (shown, 0);
        }
        state.rows = rows;
        true
    }

    fn choose(&self, input: Input, slot: usize, options: Options, reader: &mut dyn Reader) -> bool {
        let (answer, deed, path, page, checked) = {
            let mut state = self.state();
            let deeds = state.deeds(slot);
            let answer = options.input(input, &deeds);
            state.menu = if let Answer::Open(options) = answer { Some((slot, options)) } else { None };
            let deed = if let Answer::Do(at) = answer { deeds.get(at).copied() } else { None };
            (answer, deed, state.shown[slot].book.path.clone(), state.rows.page(), state.checked)
        };
        match deed {
            Some(START_OVER) => reader.start_over(&path),
            Some(_) => reader.delete_book(&path),
            None => return answer != Answer::Open(options),
        }
        let new = State::new(page, checked, reader);
        *self.state() = new;
        true
    }

    /// Returns whether the screen must be drawn again.
    pub fn input(&self, input: Input, reader: &mut dyn Reader) -> bool {
        let (menu, mut rows) = {
            let state = self.state();
            (state.menu, state.rows)
        };
        if let Some((slot, options)) = menu {
            return self.choose(input, slot, options, reader);
        }
        let chosen = match rows.input(input) {
            Moved::Yes => return self.go(rows, reader),
            Moved::Stays => return false,
            Moved::Chosen(at) => at,
            Moved::No => match input {
                Input::Menu(line) => {
                    return View::ALL.get(line).is_some_and(|(view, _)| self.change_view(*view, reader));
                }
                Input::Tap(CONNECT) => {
                    reader.connect_phone();
                    return false;
                }
                Input::Tap(value) => value - BOOK,
                Input::Hold(value) => {
                    let slot = value.checked_sub(BOOK).filter(|at| rows.shown().contains(at));
                    self.state().menu = slot.map(|at| (at - rows.shown().start, Options::default()));
                    return slot.is_some();
                }
                Input::Back => {
                    reader.close();
                    return false;
                }
                _ => return false,
            },
        };
        let book = {
            let state = self.state();
            let book = chosen.checked_sub(rows.shown().start).and_then(|slot| state.shown.get(slot));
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
        // What the menu is about must stay where it is.
        if self.state().menu.is_some() {
            return false;
        }
        loop {
            let mut state = self.state();
            let slot = state.next_cover;
            let Some(shown) = state.shown.get(slot) else {
                let checked = std::mem::replace(&mut state.checked, true);
                let page = state.rows.page();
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
}

impl Content for Library {
    fn window(&self) -> Window {
        let state = self.state();
        // There is nothing to be shown one way or the other.
        let views = if state.shown.is_empty() { &[][..] } else { &View::ALL[..] };
        let menu = views.iter().map(|(view, name)| Item::new(*name).chosen(*view == state.view)).collect();
        Window { menu, covered: state.menu.is_some(), ..Window::default() }
    }

    fn draw(&self, canvas: &mut dyn Canvas, area: Rect) {
        let state = self.state();
        if state.shown.is_empty() {
            let button = Rect { y: area.bottom() - sizes::TOUCH, height: sizes::TOUCH, ..area };
            Button { title: "Connect a Phone", value: CONNECT }.draw(canvas, button);
            let space = Rect { height: button.y - area.y, ..area };
            Notice { title: "No books yet", text: "The first one comes from your phone" }.draw(canvas, space);
            return;
        }
        if let Some(heading) = state.heading(area) {
            let detail = state.rows.label().map(|label| label.text).unwrap_or_default();
            Heading { title: "All Books", detail: &detail }.draw(canvas, heading);
        }
        let first = state.rows.shown().start;
        let marked = state.menu.map(|(slot, _)| first + slot).or(state.rows.cursor());
        for (slot, (shown, place)) in state.shown.iter().zip(state.places(area)).enumerate() {
            let Shown { book, progress, cover, .. } = shown;
            let (image, focus) = (cover.as_deref(), marked == Some(first + slot));
            if state.menu.is_none() {
                canvas.holdable(place, BOOK + first + slot);
            }
            if slot == 0 && state.has_shelf() {
                let image = Cover { title: &book.title, image, slot, focus };
                image.draw(canvas, Rect { width: Cover::width(COVER), ..place });
                let left = place.x + Cover::width(COVER) + spacing::L;
                draw_latest(shown, canvas, Rect::new(left, place.y, place.right() - left, COVER));
                if state.rows.count() > 1 {
                    Line.draw(canvas, Rect { y: place.bottom() + spacing::L, ..area });
                }
            } else {
                BookRow { title: &book.title, author: &book.author, progress: *progress, image, slot, focus }
                    .draw(canvas, place);
            }
        }
    }

    fn draw_over(&self, canvas: &mut dyn Canvas, screen: Rect) {
        let state = self.state();
        let Some((slot, options)) = state.menu else { return };
        let Some(place) = state.places(Window::default().content(screen)).nth(slot) else { return };
        options.draw(canvas, screen, place, &state.deeds(slot));
    }
}

/// The book above the list, if there is one, and those of the page.
fn load(view: View, rows: Rows, latest: Option<Latest>, reader: &mut dyn Reader) -> Vec<Shown> {
    let above = usize::from(latest.is_some());
    let has_shelf = rows.page() == 0;
    let mut left = rows.shown().len() - if has_shelf { above } else { 0 };
    let mut row = rows.shown().start.saturating_sub(above);
    let left_out = latest.as_ref().and_then(|latest| latest.row);
    // The one above is not counted, so those after it are one further on.
    row += usize::from(left_out.is_some_and(|out| out <= row));
    let mut books: Vec<(Book, i16)> =
        latest.filter(|_| has_shelf).map(|latest| (latest.book, COVER)).into_iter().collect();
    if left > 0 {
        reader.library_books(row, &mut |book| {
            if left_out != Some(row) {
                books.push((book, view.height()));
                left -= 1;
            }
            row += 1;
            left > 0
        });
    }
    let known = |(book, height): (Book, i16)| Shown {
        progress: reader.progress(&book.path),
        cover: if height == BookRow::LOW_HEIGHT { None } else { reader.find_cover(&book.path, height) },
        book,
        height,
    };
    books.into_iter().map(known).collect()
}

impl State {
    fn new(page: usize, checked: bool, reader: &mut dyn Reader) -> Self {
        let (view, count) = (reader.view(), reader.count_books());
        let latest = reader.latest_book().map(|book| Latest { row: reader.row_of(&book.path), book });
        let (most, below_latest) = view.rows();
        let (above, first) = if latest.is_some() { (1, 1 + below_latest) } else { (0, most) };
        let others = count - usize::from(latest.as_ref().is_some_and(|latest| latest.row.is_some()));
        let rows = Rows::new(above + others, first, most).at(page);
        let shown = load(view, rows, latest.clone(), reader);
        Self { view, latest, rows, shown, next_cover: 0, checked, menu: None }
    }

    fn deeds(&self, slot: usize) -> Vec<Deed<'static>> {
        let is_begun = self.shown[slot].progress.is_some_and(|progress| progress > 0);
        is_begun.then_some(START_OVER).into_iter().chain([DELETE]).collect()
    }

    /// Whether the book that is being read stands above the others on this page.
    fn has_shelf(&self) -> bool {
        self.rows.page() == 0 && self.latest.is_some()
    }

    /// Above the list, if there is one on this page.
    fn heading(&self, area: Rect) -> Option<Rect> {
        let shelf = usize::from(self.has_shelf());
        let y = if self.has_shelf() { area.y + COVER + spacing::L + spacing::S } else { area.y };
        (self.shown.len() > shelf).then_some(Rect { y, height: Heading::HEIGHT, ..area })
    }

    /// Where each of the shown books is.
    fn places(&self, area: Rect) -> impl Iterator<Item = Rect> {
        let below = self.heading(area).map_or(area.y, |heading| heading.bottom() + spacing::S);
        let shelf = self.has_shelf();
        let mut y = below;
        self.shown.iter().enumerate().map(move |(slot, shown)| {
            if slot == 0 && shelf {
                return Rect { height: shown.height, ..area };
            }
            let place = Rect { y, height: shown.height, ..area };
            y = place.bottom() + self.view.gap();
            place
        })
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
