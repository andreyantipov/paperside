//! The book that is open: which page is shown, what has to be laid out for it, and what lies over it.
//!
//! A chapter is laid out page by page, and a long one takes seconds. So only what is needed comes before the page is
//! shown, and the rest while nobody turns pages.

mod panel;

use panel::Panel;
use paperside_ui::canvas::{Canvas, Rect};
use paperside_ui::presentation::menu::Item;

/// How many pages are laid out at once while somebody waits for one of them, and while nobody does.
const WAITING: usize = 8;
const RESTING: usize = 2;
/// So close to the last page that is there, the next ones are laid out.
const NEAR: usize = 15;
/// How many links can be followed and still lead back.
const WAY_BACK: usize = 16;

/// Where somebody reads. The text stays what it is when the size of the letters changes, and the page does not.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Place {
    pub chapter: usize,
    pub page: usize,
    /// How many pages the chapter has, as far as it is known.
    pub pages: usize,
    /// How many letters of the chapter come before the page.
    pub text: Option<u32>,
}

/// Where a book opens.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Start {
    /// It was never open. The text begins in this chapter.
    New(usize),
    /// Somebody has read it, but the place cannot be read. It stays on the card until a page is turned.
    Lost(usize),
    At(Place),
}

impl Start {
    /// From what `save` has written, if there is anything: the chapter, the page and the number of pages in 16 bits
    /// each, and the letters before the page in 32 bits. The last two are missing in older ones.
    pub fn from_bytes(bytes: Option<&[u8]>, first: usize) -> Self {
        let Some(bytes) = bytes else { return Self::New(first) };
        let number = |at: usize| match bytes.get(at..at + 2) {
            Some(&[low, high]) => usize::from(u16::from_le_bytes([low, high])),
            _ => 0,
        };
        let text = match bytes.get(6..) {
            Some(&[a, b, c, d]) => Some(u32::from_le_bytes([a, b, c, d])),
            _ => None,
        };
        // A page that is not known yet is written as the largest number.
        let page = Some(number(2)).filter(|page| *page != usize::from(u16::MAX)).unwrap_or(0);
        match bytes.len() {
            4 | 6 | 10 => Self::At(Place { chapter: number(0), page, pages: number(4), text }),
            _ => Self::Lost(first),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// Some of the pages are there, or none, and nobody makes the others.
    Waiting,
    Building,
    Done,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Layout {
    pub state: State,
    /// Those that can be shown.
    pub pages: usize,
    /// All of them, which is a guess before it is done.
    pub total: usize,
}

/// A line of the contents.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Entry {
    pub title: String,
    pub level: u8,
    pub chapter: usize,
    /// Where in the chapter it is, or nothing for its beginning.
    pub anchor: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Setting {
    /// In points.
    Size = 0,
    /// From line to line, in percent of the size.
    Spacing = 1,
    Margins = 2,
}

/// What the reader needs from the book and the device.
pub trait Book {
    fn title(&mut self) -> String;
    fn chapters(&mut self) -> usize;
    fn start(&mut self) -> Start;
    fn save(&mut self, place: &Place) -> bool;
    /// How much of the book comes before this part of the chapter. Both are from 0 to 1.
    fn progress(&mut self, chapter: usize, read: f32) -> f32;

    /// Takes the chapter, with the pages that are on the card.
    fn open(&mut self, chapter: usize) -> bool;
    /// Gives it back. What is laid out stays on the card.
    fn close(&mut self);
    /// Gives it back and forgets its pages, which are damaged.
    fn discard(&mut self);
    fn layout(&mut self) -> Layout;
    /// Begins to lay out the chapter.
    fn begin(&mut self) -> bool;
    /// Lays out some more pages.
    fn build(&mut self, pages: usize) -> bool;
    /// How many letters come before the page.
    fn text_before(&mut self, page: usize) -> Option<u32>;
    fn page_with(&mut self, text: u32) -> Option<usize>;
    fn page_of(&mut self, anchor: &str) -> Option<usize>;
    /// Reads the page, to be drawn next.
    fn load(&mut self, page: usize) -> bool;

    /// Where a link leads: the chapter, and the anchor in it.
    fn resolve(&mut self, link: &str, chapter: usize) -> Option<(usize, String)>;
    fn count_entries(&mut self) -> usize;
    fn entry(&mut self, at: usize) -> Entry;
    /// The line of the contents that the page belongs to.
    fn entry_of(&mut self, chapter: usize, page: usize) -> Option<usize>;

    fn setting(&mut self, setting: Setting) -> u16;
    /// The next value of a setting, or the one before. Returns whether there is one.
    fn change(&mut self, setting: Setting, more: bool) -> bool;
    /// To all books. This one is not open any more.
    fn leave(&mut self);
}

enum Goal {
    Page(usize),
    /// The same, but past the last page is the next chapter.
    Next(usize),
    Last,
    Text {
        text: u32,
        /// A picture has no letters, so several pages can begin at the same one.
        page: usize,
    },
    Anchor(String),
}

impl From<&Place> for Goal {
    fn from(place: &Place) -> Self {
        place.text.map_or(Self::Page(place.page), |text| Self::Text { text, page: place.page })
    }
}

enum Found {
    Page(usize),
    /// The chapter ends before it.
    Beyond,
    Failed,
}

/// What is to be drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scene {
    /// The page that was loaded, and how much of the book is read at its end, in percent.
    Page { page: usize, total: usize, percent: u8 },
    /// The book is over.
    End,
    /// The chapter cannot be shown, and the others can.
    Failed,
}

/// What lies over the page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Cover {
    Nothing = 0,
    Part = 1,
    Everything = 2,
}

pub struct Reader {
    chapters: usize,
    chapter: usize,
    page: usize,
    /// Until it is found, the page means nothing.
    goal: Option<Goal>,
    /// The scene is the one that was decided last. Until then there is nothing to turn.
    prepared: bool,
    open: bool,
    ended: bool,
    /// Nothing more can be laid out in this chapter.
    stuck: bool,
    scene: Scene,
    saved: Option<Place>,
    way_back: Vec<Place>,
    panel: Panel,
    /// How many lines of the contents fit on the screen.
    rows: usize,
}

impl Reader {
    pub fn new(book: &mut dyn Book) -> Self {
        let chapters = book.chapters();
        let last = chapters.saturating_sub(1);
        let (chapter, goal, saved) = match book.start() {
            Start::New(chapter) => (chapter.min(last), Goal::Page(0), None),
            Start::Lost(chapter) => {
                let chapter = chapter.min(last);
                (chapter, Goal::Page(0), Some(Place { chapter, ..Place::default() }))
            }
            // It was read to the end, and opens where the end can be read again.
            Start::At(place) if place.chapter >= chapters => (last, Goal::Last, None),
            Start::At(place) => (place.chapter, Goal::from(&place), None),
        };
        Self {
            chapters,
            chapter,
            page: 0,
            goal: Some(goal),
            prepared: false,
            open: false,
            ended: chapters == 0,
            stuck: false,
            scene: Scene::Failed,
            saved,
            way_back: Vec::new(),
            panel: Panel::None,
            rows: 1,
        }
    }

    pub const fn is_at_end(&self) -> bool {
        self.ended
    }

    pub const fn cover(&self) -> Cover {
        self.panel.cover()
    }

    /// Returns whether there is another page, which must be drawn then.
    pub fn turn(&mut self, forward: bool, book: &mut dyn Book) -> bool {
        if self.ended {
            return !forward && self.return_from_end();
        }
        if !std::mem::replace(&mut self.prepared, false) {
            return false;
        }
        let shown = self.goal.is_none();
        match (forward, shown) {
            (true, true) => self.goal = Some(Goal::Next(self.page + 1)),
            (true, false) => self.go_on(book),
            (false, true) if self.page > 0 => self.goal = Some(Goal::Page(self.page - 1)),
            (false, _) if self.chapter > 0 => self.go(self.chapter - 1, Goal::Last, book),
            (false, _) => {
                self.prepared = true;
                return false;
            }
        }
        true
    }

    /// To the beginning of the next chapter, or of this one and then of the one before.
    pub fn skip(&mut self, forward: bool, book: &mut dyn Book) -> bool {
        if self.ended {
            return !forward && self.return_from_end();
        }
        if !self.prepared || (!forward && self.chapter == 0 && self.page == 0) {
            return false;
        }
        self.prepared = false;
        if forward {
            self.go_on(book);
        } else if self.page > 0 {
            self.goal = Some(Goal::Page(0));
        } else {
            self.go(self.chapter - 1, Goal::Page(0), book);
        }
        true
    }

    pub fn return_from_end(&mut self) -> bool {
        self.ended = self.chapters == 0;
        self.goal = Some(Goal::Last);
        !self.ended
    }

    /// Returns whether the link leads anywhere in the book.
    pub fn follow(&mut self, link: &str, book: &mut dyn Book) -> bool {
        let Some((chapter, anchor)) = book.resolve(link, self.chapter) else { return false };
        if chapter >= self.chapters {
            return false;
        }
        if self.way_back.len() == WAY_BACK {
            self.way_back.remove(0);
        }
        let place = self.place(book);
        self.way_back.push(place);
        self.go_to(chapter, anchor, book);
        true
    }

    /// The text has another shape now: its size, its margins or the screen have changed.
    pub fn lay_out_again(&mut self, book: &mut dyn Book) {
        if self.goal.is_none() {
            let place = self.place(book);
            self.goal = Some(Goal::from(&place));
        }
        self.stuck = false;
        self.close(book);
    }

    /// Finds the page to show, and lays out the chapter as far as that needs.
    pub fn prepare(&mut self, book: &mut dyn Book) -> Scene {
        self.scene = self.find_scene(book);
        self.prepared = true;
        self.scene
    }

    /// Saves the place once its page is shown.
    pub fn keep(&mut self, book: &mut dyn Book) {
        let is_last = self.ended || self.is_last_page(book);
        // The home screen knows a book that is read to the end by this place.
        let place = if is_last { Place { chapter: self.chapters, ..Place::default() } } else { self.place(book) };
        let same = |saved: &Place| {
            (saved.chapter, saved.page) == (place.chapter, place.page)
                && (saved.text.is_none() || saved.text == place.text)
        };
        if (self.ended || self.goal.is_none()) && !self.saved.as_ref().is_some_and(same) && book.save(&place) {
            self.saved = Some(place);
        }
    }

    /// Whether `idle` has something to do.
    pub fn is_busy(&self, book: &mut dyn Book) -> bool {
        self.open && !self.ended && !self.stuck && book.layout().state == State::Building
    }

    /// Lays out a little more of the chapter. Returns whether the page must be drawn again.
    pub fn idle(&mut self, book: &mut dyn Book) -> bool {
        if !self.open || self.ended || self.stuck || self.goal.is_some() {
            return false;
        }
        let Layout { state, pages, .. } = book.layout();
        match state {
            State::Done => return false,
            State::Waiting => self.stuck = self.page + NEAR >= pages && !book.begin(),
            // It ends the book, which is known only now.
            State::Building if book.build(RESTING) => return self.is_last_page(book),
            State::Building => {
                // The pages so far are on the card, so the one that is shown comes back.
                self.lay_out_again(book);
                self.stuck = true;
                return true;
            }
        }
        false
    }

    /// What hangs from the name of the app while the book is open.
    pub fn menu(&self) -> Vec<Item> {
        panel::menu(self).into_iter().map(|(item, _)| item).collect()
    }

    /// A line of that was touched. Returns whether the page must be drawn again.
    pub fn choose(&mut self, line: usize, book: &mut dyn Book) -> bool {
        panel::choose(self, line, book)
    }

    /// A touch of something that lies over the page. Returns whether it must be drawn again.
    pub fn press(&mut self, value: usize, book: &mut dyn Book) -> bool {
        panel::press(self, value, book)
    }

    /// Turns the pages of what lies over the page, if it has any.
    pub fn turn_panel(&mut self, forward: bool, book: &mut dyn Book) -> bool {
        self.panel.turn(forward, self.rows, book)
    }

    pub fn close_panel(&mut self) {
        self.panel = Panel::None;
    }

    /// Draws what lies over the page, or why there is none.
    pub fn draw(&mut self, canvas: &mut dyn Canvas, screen: Rect, book: &mut dyn Book) {
        panel::draw(self, canvas, screen, book);
    }

    fn go(&mut self, chapter: usize, goal: Goal, book: &mut dyn Book) {
        if chapter != self.chapter || matches!(self.scene, Scene::Failed) {
            self.close(book);
            self.stuck = false;
        }
        (self.chapter, self.goal, self.ended) = (chapter, Some(goal), false);
    }

    fn go_to(&mut self, chapter: usize, anchor: String, book: &mut dyn Book) {
        let goal = if anchor.is_empty() { Goal::Page(0) } else { Goal::Anchor(anchor) };
        self.go(chapter, goal, book);
    }

    fn go_on(&mut self, book: &mut dyn Book) {
        if self.chapter + 1 < self.chapters {
            self.go(self.chapter + 1, Goal::Page(0), book);
        } else {
            self.ended = true;
        }
    }

    fn go_back(&mut self, book: &mut dyn Book) {
        if let Some(place) = self.way_back.pop() {
            self.go(place.chapter, Goal::from(&place), book);
        }
    }

    fn close(&mut self, book: &mut dyn Book) {
        if std::mem::replace(&mut self.open, false) {
            book.close();
        }
    }

    fn place(&self, book: &mut dyn Book) -> Place {
        let (pages, text) =
            if self.open { (book.layout().total, book.text_before(self.page)) } else { Default::default() };
        Place { chapter: self.chapter, page: self.page, pages, text }
    }

    fn is_last_page(&self, book: &mut dyn Book) -> bool {
        if !self.open || self.goal.is_some() || self.chapter + 1 != self.chapters {
            return false;
        }
        let Layout { state, pages, .. } = book.layout();
        state == State::Done && self.page + 1 >= pages
    }

    fn find_scene(&mut self, book: &mut dyn Book) -> Scene {
        let mut backward = matches!(self.goal, Some(Goal::Last));
        let mut damaged = false;
        while !self.ended {
            match self.find(book) {
                Found::Page(page) => {
                    if book.load(page) {
                        (self.page, self.goal) = (page, None);
                        return self.describe(book);
                    }
                    if std::mem::replace(&mut damaged, true) {
                        break;
                    }
                    // What is on the card can be damaged. It is made once more, from the book.
                    self.goal = Some(Goal::Page(page));
                    self.open = false;
                    book.discard();
                }
                // There is nothing to see in an empty chapter, so the way goes on behind it.
                Found::Beyond if backward && self.chapter > 0 => self.go(self.chapter - 1, Goal::Last, book),
                Found::Beyond => {
                    backward = false;
                    self.go_on(book);
                }
                Found::Failed => break,
            }
        }
        if self.ended {
            return Scene::End;
        }
        self.close(book);
        self.page = 0;
        Scene::Failed
    }

    fn describe(&self, book: &mut dyn Book) -> Scene {
        let total = book.layout().total.max(self.page + 1);
        let read = (self.page + 1) as f32 / total as f32;
        let percent = (book.progress(self.chapter, read) * 100.0).round() as u8;
        // Rounding must not end a book before its last page.
        let percent = if self.is_last_page(book) { 100 } else { percent.min(99) };
        Scene::Page { page: self.page, total, percent }
    }

    fn find(&mut self, book: &mut dyn Book) -> Found {
        if !self.open {
            if !book.open(self.chapter) {
                return Found::Failed;
            }
            self.open = true;
        }
        loop {
            let Layout { state, pages, .. } = book.layout();
            let done = state == State::Done;
            if done && pages == 0 {
                return Found::Beyond;
            }
            let last = done.then(|| pages - 1);
            let found = match &self.goal {
                None => (self.page < pages).then_some(self.page).or(last),
                Some(Goal::Page(page)) => (*page < pages).then_some(*page).or(last),
                Some(Goal::Next(page)) if *page < pages => Some(*page),
                Some(Goal::Next(_)) if done => return Found::Beyond,
                Some(Goal::Next(_)) => None,
                Some(Goal::Last) => last,
                Some(Goal::Text { text, page }) => {
                    if *page < pages && book.text_before(*page) == Some(*text) {
                        Some(*page)
                    } else if done || (pages > 0 && book.text_before(pages - 1) >= Some(*text)) {
                        book.page_with(*text).filter(|page| *page < pages).or(last)
                    } else {
                        None
                    }
                }
                // Some books have links to what is not there. Their chapter is still the right one.
                Some(Goal::Anchor(anchor)) => book.page_of(anchor).filter(|page| *page < pages).or(done.then_some(0)),
            };
            if let Some(page) = found {
                return Found::Page(page);
            }
            let works = if state == State::Waiting { book.begin() } else { book.build(WAITING) };
            if !works {
                return Found::Failed;
            }
        }
    }
}
