use std::collections::HashMap;

use books_app::reader::{Book, Cover, Entry, Layout, Place, Reader, Scene, Setting, Start, State};
use paperside_ui::canvas::Rect;
use paperside_ui::testing::{Page, SCREEN};

const LETTERS: u32 = 1000;
/// The lines of the menu. To go back is only there after a link was followed.
const CONTENTS: usize = 0;
const TEXT: usize = 1;
const BACK: usize = 2;
const ALL_BOOKS: usize = 2;
/// The values of a touch.
const LARGER: usize = 2;
const FIRST_ENTRY: usize = 7;

/// A book whose chapters have so many letters. A page has 100 of them, and fewer if they are larger.
struct Fake {
    chapters: Vec<u32>,
    start: Start,
    saved: Vec<Place>,
    /// How many pages of a chapter are on the card.
    card: HashMap<usize, usize>,
    open: Option<(usize, bool)>,
    /// Reading or making pages fails in this chapter.
    broken: Option<usize>,
    /// The pages of this chapter on the card are damaged.
    damaged: Option<usize>,
    built: usize,
    size: u16,
    entries: usize,
    left: bool,
}

impl Fake {
    fn new(pages: &[u32]) -> Self {
        Self {
            chapters: pages.iter().map(|pages| pages * 100).collect(),
            start: Start::New(0),
            saved: Vec::new(),
            card: HashMap::new(),
            open: None,
            broken: None,
            damaged: None,
            built: 0,
            size: 10,
            entries: pages.len(),
            left: false,
        }
    }
    fn at(pages: &[u32], chapter: usize, page: usize, text: Option<u32>) -> Self {
        Self { start: Start::At(Place { chapter, page, pages: 0, text }), ..Self::new(pages) }
    }
    fn on_page(&self) -> u32 {
        LETTERS / u32::from(self.size)
    }
    fn chapter(&self) -> usize {
        self.open.expect("a chapter is open").0
    }
    fn all(&self, chapter: usize) -> usize {
        self.chapters[chapter].div_ceil(self.on_page()) as usize
    }
}

impl Book for Fake {
    fn leave(&mut self) {
        self.left = true;
    }
    fn title(&mut self) -> String {
        "A Book with a Rather Long Title That Goes On and On".into()
    }
    fn chapters(&mut self) -> usize {
        self.chapters.len()
    }
    fn start(&mut self) -> Start {
        self.start.clone()
    }
    fn save(&mut self, place: &Place) -> bool {
        self.saved.push(place.clone());
        true
    }
    fn progress(&mut self, chapter: usize, read: f32) -> f32 {
        let before: u32 = self.chapters[..chapter].iter().sum();
        (before as f32 + self.chapters[chapter] as f32 * read) / self.chapters.iter().sum::<u32>() as f32
    }
    fn open(&mut self, chapter: usize) -> bool {
        assert!(self.open.is_none(), "the last chapter was not given back");
        self.open = Some((chapter, false));
        true
    }
    fn close(&mut self) {
        self.open = None;
    }
    fn discard(&mut self) {
        self.card.remove(&self.chapter());
        self.damaged = None;
        self.open = None;
    }
    fn layout(&mut self) -> Layout {
        let (chapter, building) = self.open.expect("a chapter is open");
        let pages = self.card.get(&chapter).copied();
        let total = self.all(chapter);
        let state = match pages {
            Some(pages) if pages >= total => State::Done,
            _ if building => State::Building,
            _ => State::Waiting,
        };
        Layout { state, pages: pages.unwrap_or(0), total }
    }
    fn begin(&mut self) -> bool {
        let (chapter, building) = self.open.expect("a chapter is open");
        assert!(!building);
        self.open = Some((chapter, true));
        self.broken != Some(chapter)
    }
    fn build(&mut self, pages: usize) -> bool {
        let chapter = self.chapter();
        let total = self.all(chapter);
        let ready = self.card.entry(chapter).or_default();
        *ready = (*ready + pages).min(total);
        self.built += pages;
        self.broken != Some(chapter)
    }
    fn text_before(&mut self, page: usize) -> Option<u32> {
        (page < self.layout().pages).then(|| page as u32 * self.on_page())
    }
    fn page_with(&mut self, text: u32) -> Option<usize> {
        Some((text / self.on_page()) as usize)
    }
    fn page_of(&mut self, anchor: &str) -> Option<usize> {
        anchor.parse().ok().filter(|page| *page < self.layout().pages)
    }
    fn load(&mut self, page: usize) -> bool {
        assert!(page < self.layout().pages);
        self.damaged != Some(self.chapter())
    }
    fn resolve(&mut self, link: &str, chapter: usize) -> Option<(usize, String)> {
        let (file, anchor) = link.split_once('#')?;
        Some((if file.is_empty() { chapter } else { file.parse().ok()? }, anchor.into()))
    }
    fn count_entries(&mut self) -> usize {
        self.entries
    }
    fn entry(&mut self, at: usize) -> Entry {
        let title = format!("Chapter {at} in Which a Great Many Things Happen");
        Entry { title, level: (at % 6) as u8, chapter: at, anchor: String::new() }
    }
    fn entry_of(&mut self, chapter: usize, _: usize) -> Option<usize> {
        (chapter < self.entries).then_some(chapter)
    }
    fn setting(&mut self, _: Setting) -> u16 {
        self.size
    }
    fn change(&mut self, _: Setting, more: bool) -> bool {
        assert!(self.open.is_none(), "the chapter still has its old pages");
        self.card.clear();
        self.size = if more { self.size * 2 } else { self.size / 2 };
        true
    }
}

/// What the device does to show a page. Returns the chapter and the page.
fn show(reader: &mut Reader, book: &mut Fake) -> (usize, usize) {
    let scene = reader.prepare(book);
    let mut page = Page::default();
    reader.draw(&mut page, SCREEN, book);
    assert_eq!(page.problems(), [""; 0], "{:?}", page.texts);
    reader.keep(book);
    match scene {
        Scene::Page { page, .. } => (book.chapter(), page),
        Scene::End => (book.chapters.len(), 0),
        Scene::Failed => (usize::MAX, 0),
    }
}

fn rest(reader: &mut Reader, book: &mut Fake) {
    for _ in 0..1000 {
        if reader.idle(book) {
            show(reader, book);
        }
    }
}

#[test]
fn every_page_comes_once_in_both_directions() {
    let mut book = Fake::new(&[3, 1, 20]);
    let mut reader = Reader::new(&mut book);
    let mut pages = vec![show(&mut reader, &mut book)];
    while reader.turn(true, &mut book) {
        pages.push(show(&mut reader, &mut book));
    }
    let all = [3, 1, 20].iter().enumerate().flat_map(|(chapter, pages)| (0..*pages).map(move |page| (chapter, page)));
    let mut all: Vec<_> = all.collect();
    all.push((3, 0));
    assert_eq!(pages, all);
    assert!(reader.is_at_end());

    let mut back = Vec::new();
    while reader.turn(false, &mut book) {
        back.push(show(&mut reader, &mut book));
    }
    all.pop();
    all.reverse();
    assert_eq!(back, all);
}

#[test]
fn a_page_does_not_wait_for_the_whole_chapter() {
    let mut book = Fake::new(&[5000]);
    let mut reader = Reader::new(&mut book);
    show(&mut reader, &mut book);
    assert_eq!(book.built, 8);
    assert!(reader.is_busy(&mut book));
    for _ in 0..2500 {
        assert!(!reader.idle(&mut book));
    }
    assert_eq!(book.card[&0], 5000);
    assert!(!reader.is_busy(&mut book));
}

#[test]
fn a_chapter_that_is_half_done_goes_on_when_its_end_is_near() {
    let mut book = Fake::new(&[100]);
    book.card.insert(0, 40);
    let mut reader = Reader::new(&mut book);
    show(&mut reader, &mut book);
    rest(&mut reader, &mut book);
    assert_eq!(book.built, 0);
    for _ in 0..25 {
        reader.turn(true, &mut book);
        show(&mut reader, &mut book);
    }
    rest(&mut reader, &mut book);
    assert_eq!(book.card[&0], 100);
}

#[test]
fn a_book_opens_where_it_was_closed() {
    for text in [Some(3300), None] {
        let mut book = Fake::at(&[5, 50], 1, 33, text);
        let mut reader = Reader::new(&mut book);
        assert_eq!(show(&mut reader, &mut book), (1, 33));
        assert!(book.card[&1] < 50);
    }
    // The place comes from the iPhone, where pages are something else.
    let mut book = Fake::at(&[5, 50], 1, 2, Some(4250));
    let mut reader = Reader::new(&mut book);
    assert_eq!(show(&mut reader, &mut book), (1, 42));
}

#[test]
fn a_saved_place_is_read_in_all_its_forms() {
    let at = |chapter, page, pages, text| Start::At(Place { chapter, page, pages, text });
    for (bytes, start) in [
        (None, Start::New(2)),
        (Some(&[][..]), Start::Lost(2)),
        (Some(&[1, 0, 3]), Start::Lost(2)),
        (Some(&[1, 1, 3, 0]), at(257, 3, 0, None)),
        (Some(&[1, 0, 255, 255, 9, 0]), at(1, 0, 9, None)),
        (Some(&[1, 0, 3, 0, 9, 0, 0, 1, 0, 0]), at(1, 3, 9, Some(256))),
    ] {
        assert_eq!(Start::from_bytes(bytes, 2), start);
    }
}

#[test]
fn a_new_book_begins_with_its_text_and_is_saved() {
    let mut book = Fake { start: Start::New(1), ..Fake::new(&[1, 5]) };
    let mut reader = Reader::new(&mut book);
    assert_eq!(show(&mut reader, &mut book), (1, 0));
    assert_eq!(book.saved, [Place { chapter: 1, page: 0, pages: 5, text: Some(0) }]);
}

#[test]
fn a_place_that_cannot_be_read_stays_until_a_page_is_turned() {
    let mut book = Fake { start: Start::Lost(0), ..Fake::new(&[5]) };
    let mut reader = Reader::new(&mut book);
    show(&mut reader, &mut book);
    show(&mut reader, &mut book);
    assert_eq!(book.saved, []);
    reader.turn(true, &mut book);
    show(&mut reader, &mut book);
    assert_eq!(book.saved.len(), 1);
}

#[test]
fn the_last_page_ends_the_book_and_opens_again() {
    let mut book = Fake::new(&[2, 2]);
    let mut reader = Reader::new(&mut book);
    let mut percents = Vec::new();
    for _ in 0..4 {
        show(&mut reader, &mut book);
        if let Scene::Page { percent, .. } = reader.prepare(&mut book) {
            percents.push(percent);
        }
        reader.turn(true, &mut book);
    }
    assert_eq!(percents, [25, 50, 75, 100]);
    let end = book.saved.last().unwrap().clone();
    assert_eq!(end, Place { chapter: 2, ..Place::default() });

    book.close();
    book.start = Start::At(end);
    let mut reader = Reader::new(&mut book);
    assert_eq!(show(&mut reader, &mut book), (1, 1));
}

#[test]
fn the_end_is_known_only_when_the_last_chapter_is_done() {
    let mut book = Fake::new(&[8]);
    book.chapters[0] = 850;
    let mut reader = Reader::new(&mut book);
    for _ in 0..7 {
        show(&mut reader, &mut book);
        reader.turn(true, &mut book);
    }
    let Scene::Page { page: 7, percent, .. } = reader.prepare(&mut book) else { panic!() };
    assert!(percent < 100);
    reader.turn(true, &mut book);
    assert_eq!(show(&mut reader, &mut book), (0, 8));
}

#[test]
fn larger_letters_leave_the_reader_at_the_same_words() {
    let mut book = Fake::at(&[5, 50], 1, 20, Some(2000));
    let mut reader = Reader::new(&mut book);
    show(&mut reader, &mut book);
    reader.choose(TEXT, &mut book);
    reader.press(LARGER, &mut book);
    assert_eq!(reader.cover(), Cover::Part);
    assert_eq!(show(&mut reader, &mut book), (1, 40));
    assert_eq!(book.saved.last().unwrap().text, Some(2000));
    reader.press(LARGER - 1, &mut book);
    assert_eq!(show(&mut reader, &mut book), (1, 20));
}

#[test]
fn a_link_leads_there_and_back() {
    let mut book = Fake::new(&[5, 50]);
    let mut reader = Reader::new(&mut book);
    show(&mut reader, &mut book);
    reader.turn(true, &mut book);
    show(&mut reader, &mut book);
    assert!(!reader.follow("https://example.com", &mut book));
    assert!(reader.follow("1#30", &mut book));
    assert_eq!(show(&mut reader, &mut book), (1, 30));
    assert!(reader.follow("#2", &mut book));
    assert_eq!(show(&mut reader, &mut book), (1, 2));
    // What is not in the book leads to the beginning of its chapter.
    assert!(reader.follow("0#nowhere", &mut book));
    assert_eq!(show(&mut reader, &mut book), (0, 0));
    for place in [(1, 2), (1, 30), (0, 1)] {
        assert_eq!(reader.menu()[BACK].name, "Go Back");
        reader.choose(BACK, &mut book);
        assert_eq!(show(&mut reader, &mut book), place);
    }
}

#[test]
fn the_contents_lead_to_a_chapter() {
    let mut book = Fake::new(&[2; 30]);
    let mut reader = Reader::new(&mut book);
    show(&mut reader, &mut book);
    reader.choose(CONTENTS, &mut book);
    assert_eq!(reader.cover(), Cover::Everything);
    for _ in 0..4 {
        show(&mut reader, &mut book);
        reader.turn_panel(true, &mut book);
    }
    reader.press(FIRST_ENTRY + 12, &mut book);
    assert_eq!(reader.cover(), Cover::Nothing);
    assert_eq!(show(&mut reader, &mut book), (12, 0));

    // It opens where the reader is.
    reader.choose(CONTENTS, &mut book);
    let mut page = Page::default();
    reader.draw(&mut page, SCREEN, &mut book);
    assert!(page.texts.iter().any(|text| text.starts_with("Chapter 12 ")));
    assert!(page.texts.contains(&"2 of 4".into()));
}

#[test]
fn everything_fits_on_a_screen_that_is_turned() {
    let wide = Rect::new(0, 40, 800, 440);
    let mut book = Fake::new(&[2; 30]);
    let mut reader = Reader::new(&mut book);
    show(&mut reader, &mut book);
    assert!(reader.follow("20#0", &mut book));
    reader.prepare(&mut book);
    for panel in [None, Some(TEXT), Some(CONTENTS)] {
        if let Some(panel) = panel {
            reader.choose(panel, &mut book);
        }
        let mut page = Page::on(wide);
        reader.draw(&mut page, wide, &mut book);
        assert_eq!(page.problems(), [""; 0], "{:?}", page.texts);
    }
    let mut page = Page::on(wide);
    reader.draw(&mut page, wide, &mut book);
    assert!(page.texts.iter().any(|text| text.starts_with("Chapter 20 ")), "{:?}", page.texts);
}

#[test]
fn a_book_without_contents_says_so() {
    let mut book = Fake { entries: 0, ..Fake::new(&[2]) };
    let mut reader = Reader::new(&mut book);
    for panel in [CONTENTS, TEXT] {
        reader.choose(panel, &mut book);
        show(&mut reader, &mut book);
    }
}

#[test]
fn empty_chapters_are_passed_in_both_directions() {
    let mut book = Fake::new(&[0, 2, 0, 0, 1, 0]);
    let mut reader = Reader::new(&mut book);
    let mut pages = vec![show(&mut reader, &mut book)];
    while reader.turn(true, &mut book) {
        pages.push(show(&mut reader, &mut book));
    }
    assert_eq!(pages, [(1, 0), (1, 1), (4, 0), (6, 0)]);
    let mut back = Vec::new();
    for _ in 0..4 {
        reader.turn(false, &mut book);
        back.push(show(&mut reader, &mut book));
    }
    assert_eq!(back, [(4, 0), (1, 1), (1, 0), (1, 0)]);
}

#[test]
fn a_chapter_that_cannot_be_read_does_not_hold_up_the_others() {
    let mut book = Fake { broken: Some(1), ..Fake::new(&[1, 5, 1]) };
    let mut reader = Reader::new(&mut book);
    show(&mut reader, &mut book);
    reader.turn(true, &mut book);
    assert_eq!(show(&mut reader, &mut book).0, usize::MAX);
    reader.turn(true, &mut book);
    assert_eq!(show(&mut reader, &mut book), (2, 0));
    reader.turn(false, &mut book);
    assert_eq!(show(&mut reader, &mut book).0, usize::MAX);
    reader.turn(false, &mut book);
    assert_eq!(show(&mut reader, &mut book), (0, 0));
}

#[test]
fn damaged_pages_are_made_again() {
    let mut book = Fake { damaged: Some(0), ..Fake::at(&[9], 0, 4, Some(400)) };
    book.card.insert(0, 9);
    let mut reader = Reader::new(&mut book);
    assert_eq!(show(&mut reader, &mut book), (0, 4));
    assert!(book.built > 0);
}

#[test]
fn what_fails_while_nobody_waits_keeps_the_page() {
    let mut book = Fake::new(&[100]);
    let mut reader = Reader::new(&mut book);
    show(&mut reader, &mut book);
    reader.turn(true, &mut book);
    show(&mut reader, &mut book);
    book.broken = Some(0);
    assert!(reader.idle(&mut book));
    assert_eq!(show(&mut reader, &mut book), (0, 1));
    assert!(!reader.is_busy(&mut book));
    assert!(!reader.idle(&mut book));
}

#[test]
fn skipping_goes_from_chapter_to_chapter() {
    let mut book = Fake::new(&[5, 5]);
    let mut reader = Reader::new(&mut book);
    show(&mut reader, &mut book);
    let mut pages = Vec::new();
    for forward in [true, true, false, false, false] {
        reader.skip(forward, &mut book);
        pages.push(show(&mut reader, &mut book));
    }
    assert_eq!(pages, [(1, 0), (2, 0), (1, 4), (1, 0), (0, 0)]);
    assert!(!reader.skip(false, &mut book));
}

#[test]
fn a_page_that_nobody_has_seen_is_not_turned() {
    let mut book = Fake::new(&[3, 3]);
    let mut reader = Reader::new(&mut book);
    assert!(!reader.turn(true, &mut book));
    show(&mut reader, &mut book);
    assert!(reader.turn(true, &mut book));
    assert!(!reader.turn(true, &mut book));
    assert!(!reader.skip(true, &mut book));
    assert_eq!(show(&mut reader, &mut book), (0, 1));
}

#[test]
fn a_book_without_chapters_is_over_at_once() {
    let mut book = Fake::new(&[]);
    let mut reader = Reader::new(&mut book);
    assert!(reader.is_at_end());
    assert!(!reader.turn(false, &mut book));
    assert!(!reader.turn(true, &mut book));
}

#[test]
fn the_menu_leads_to_all_books() {
    let mut book = Fake::new(&[3]);
    let mut reader = Reader::new(&mut book);
    show(&mut reader, &mut book);
    let names: Vec<_> = reader.menu().into_iter().map(|item| item.name.to_string()).collect();
    assert_eq!(names, ["Contents", "Text", "All Books"]);
    assert!(!reader.choose(ALL_BOOKS, &mut book));
    assert!(book.left);
}
