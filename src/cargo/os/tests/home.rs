mod support;

use paperside_os::canvas::{Canvas, Font, Rect, Style};
use paperside_os::home::{Book, Home, Input, Place, Reader, Sync};
use support::{Page, SCREEN};

fn book(name: &str) -> Book {
    Book { path: format!("/{name}.epub"), title: name.into(), author: "Author".into() }
}

fn books(names: impl IntoIterator<Item = usize>) -> Vec<Book> {
    names.into_iter().map(|name| book(&name.to_string())).collect()
}

#[derive(Default)]
struct Fake {
    recent: Vec<Book>,
    library: Vec<Book>,
    /// What the card has once it is looked through.
    found: Option<Vec<Book>>,
    /// Books that were read from the library.
    read: usize,
    covers: Vec<String>,
    opened: Vec<String>,
    sync: Sync,
}

impl Reader for Fake {
    fn recent_books(&mut self, each: &mut dyn FnMut(Book, Option<usize>)) {
        for book in &self.recent {
            each(book.clone(), self.library.iter().position(|other| other == book));
        }
    }
    fn count_books(&mut self) -> usize {
        self.library.len()
    }
    fn library_books(&mut self, row: usize, each: &mut dyn FnMut(Book) -> bool) {
        for book in self.library.iter().skip(row) {
            self.read += 1;
            if !each(book.clone()) {
                return;
            }
        }
    }
    fn check_library(&mut self) -> bool {
        self.found.take().map(|found| self.library = found).is_some()
    }
    fn progress(&mut self, _: &str) -> Option<u8> {
        Some(42)
    }
    fn find_cover(&mut self, _: &str, _: i16) -> Option<String> {
        None
    }
    fn make_cover(&mut self, path: &str, _: i16) -> Option<String> {
        self.covers.push(path.into());
        (path != "/b.epub").then(|| format!("{path}.bmp"))
    }
    fn sync(&mut self) -> Sync {
        self.sync
    }
    fn set_sync(&mut self, on: bool) {
        self.sync = if on { Sync::On } else { Sync::Off };
    }
    fn open_book(&mut self, path: &str) {
        self.opened.push(path.into());
    }
    fn open_place(&mut self, place: Place) {
        self.opened.push(format!("{place:?}"));
    }
}

fn draw(home: &Home) -> Page {
    let mut page = Page::default();
    home.draw(&mut page, SCREEN);
    assert_eq!(page.problems(), [""; 0], "{:?}", page.texts);
    page
}

const FORWARD: Input = Input::Turn { forward: true };
const BACKWARD: Input = Input::Turn { forward: false };

#[test]
fn a_book_without_a_title_has_the_name_of_its_file() {
    let title = |path: &str, title: &str| Book::new(path.into(), title.into(), String::new()).title;
    assert_eq!(title("/Folder/Vol. 1.epub", "Vol. 1.epub"), "Vol. 1");
    assert_eq!(title("/Folder/Vol. 1.epub", ""), "Vol. 1");
    assert_eq!(title("/Folder/Vol. 1.epub", "Dracula"), "Dracula");
}

#[test]
fn the_library_follows_the_books_that_were_opened_without_repeats() {
    let mut reader = Fake {
        recent: vec![book("a"), book("b")],
        library: vec![book("b"), book("c"), book("d"), book("e")],
        ..Fake::default()
    };
    let home = Home::new(&mut reader);
    let page = draw(&home);
    assert!(page.texts.contains(&"42%".into()));
    assert_eq!(page.touch.len(), 7);
    for value in 0..7 {
        home.input(Input::Tap(value), &mut reader);
    }
    assert_eq!(reader.opened, ["/a.epub", "/b.epub", "/c.epub", "/d.epub", "/e.epub", "Sync", "Settings"]);
}

#[test]
fn every_book_is_on_one_page_whatever_was_opened() {
    for count in [1, 6, 7, 8, 16, 17, 40] {
        for opened in [vec![], vec![0], vec![3, 1, 30], (0..20).rev().collect(), vec![39, 38, 5, 100]] {
            let mut reader = Fake { recent: books(opened), library: books(0..count), ..Fake::default() };
            let mut all: Vec<_> = reader.recent.iter().chain(&reader.library).map(|book| book.path.clone()).collect();
            all.sort();
            all.dedup();
            let home = Home::new(&mut reader);
            loop {
                draw(&home);
                for value in 0..all.len() {
                    home.input(Input::Tap(value), &mut reader);
                }
                if !home.input(FORWARD, &mut reader) {
                    break;
                }
            }
            reader.opened.sort();
            assert_eq!(reader.opened, all);
        }
    }
}

#[test]
fn only_the_books_of_the_page_are_read() {
    let mut reader = Fake { library: books(0..3000), ..Fake::default() };
    let home = Home::new(&mut reader);
    assert_eq!(reader.read, 7);
    home.input(FORWARD, &mut reader);
    assert_eq!(reader.read, 16);
    assert!(draw(&home).texts.contains(&"2 of 334".into()));
}

#[test]
fn pages_turn_both_ways_and_the_number_leads_on() {
    let mut reader = Fake { library: books(0..17), ..Fake::default() };
    let home = Home::new(&mut reader);
    let number = |home: &Home| draw(home).texts.into_iter().find(|text| text.contains(" of ")).unwrap();
    assert!(!home.input(BACKWARD, &mut reader));
    for (input, expected) in [
        (FORWARD, "2 of 3"),
        (FORWARD, "3 of 3"),
        (BACKWARD, "2 of 3"),
        (Input::Back, "1 of 3"),
        (Input::Tap(19), "2 of 3"),
        (Input::Tap(19), "3 of 3"),
        (Input::Tap(19), "1 of 3"),
    ] {
        assert!(home.input(input, &mut reader));
        assert_eq!(number(&home), expected);
    }
    assert!(reader.opened.is_empty());
}

#[test]
fn a_card_from_a_computer_is_looked_through_once() {
    let mut reader = Fake { library: vec![book("a")], found: Some(books(0..9)), ..Fake::default() };
    let home = Home::new(&mut reader);
    while home.idle(&mut reader) {
        draw(&home);
    }
    assert!(draw(&home).texts.contains(&"1 of 2".into()));
    reader.found = Some(vec![]);
    assert!(!home.idle(&mut reader));
}

#[test]
fn a_page_that_is_gone_becomes_the_last_one() {
    let mut reader = Fake { library: books(0..17), found: Some(books(0..8)), ..Fake::default() };
    let home = Home::new(&mut reader);
    home.input(FORWARD, &mut reader);
    home.input(FORWARD, &mut reader);
    while home.idle(&mut reader) {}
    assert!(draw(&home).texts.contains(&"2 of 2".into()));
}

#[test]
fn new_books_have_no_progress() {
    let mut reader = Fake { library: vec![book("a")], ..Fake::default() };
    let home = Home::new(&mut reader);
    let page = draw(&home);
    assert!(page.texts.contains(&"New".into()) && !page.texts.contains(&"42%".into()));
    home.input(Input::Back, &mut reader);
    assert!(reader.opened.is_empty());
}

#[test]
fn an_empty_card_still_leads_everywhere() {
    let mut reader = Fake::default();
    let home = Home::new(&mut reader);
    assert!(draw(&home).texts.contains(&"No books yet".into()));
    home.input(Input::Tap(0), &mut reader);
    home.input(Input::Tap(9), &mut reader);
    assert_eq!(reader.opened, ["Sync"]);
}

#[test]
fn buttons_move_around_in_a_circle() {
    let mut reader = Fake { recent: vec![book("a")], ..Fake::default() };
    let home = Home::new(&mut reader);
    home.input(Input::Confirm, &mut reader);
    assert!(reader.opened.is_empty());
    for step in [Input::Previous, Input::Confirm, Input::Next, Input::Confirm, Input::Back] {
        home.input(step, &mut reader);
        draw(&home);
    }
    assert_eq!(reader.opened, ["Settings", "/a.epub", "/a.epub"]);
}

#[test]
fn buttons_go_through_all_pages() {
    let mut reader = Fake { library: books(0..17), ..Fake::default() };
    let home = Home::new(&mut reader);
    for _ in 0..19 {
        home.input(Input::Next, &mut reader);
        home.input(Input::Confirm, &mut reader);
    }
    let expected = (0..17).map(|name| format!("/{name}.epub")).chain(["Sync".into(), "Settings".into()]);
    assert_eq!(reader.opened, expected.collect::<Vec<_>>());
}

#[test]
fn covers_come_one_at_a_time_and_only_once() {
    let mut reader = Fake { recent: vec![book("a"), book("b"), book("c")], ..Fake::default() };
    let home = Home::new(&mut reader);
    assert!(home.idle(&mut reader));
    assert_eq!(draw(&home).covers, ["/a.epub.bmp"]);
    assert!(home.idle(&mut reader));
    assert_eq!(draw(&home).covers, ["/a.epub.bmp", "/c.epub.bmp"]);
    assert!(!home.idle(&mut reader));
    assert_eq!(reader.covers, ["/a.epub", "/b.epub", "/c.epub"]);
}

#[test]
fn the_grid_holds_for_every_number_of_books_and_long_names() {
    let long = "The Life and Strange Surprizing Adventures of Robinson Crusoe, of York, Mariner ".repeat(3);
    for count in 0..=17 {
        let recent = (0..count).map(|at| Book { author: long.clone(), ..book(&format!("{at} {long}")) }).collect();
        let mut reader = Fake { recent, ..Fake::default() };
        let home = Home::new(&mut reader);
        for _ in 0..=count + 2 {
            draw(&home);
            home.input(Input::Next, &mut reader);
        }
        while home.idle(&mut reader) {
            draw(&home);
        }
    }
}

#[test]
fn sync_is_a_switch_that_shows_whether_a_phone_is_there() {
    let mut reader = Fake { recent: vec![book("a")], ..Fake::default() };
    let home = Home::new(&mut reader);
    let shows = |text: &str| draw(&home).texts.iter().any(|shown| shown == text);
    assert!(shows("Sync"));

    // Turning it on leads to the codes, and turning it off leads nowhere.
    assert!(!home.input(Input::Tap(1), &mut reader));
    assert_eq!((reader.sync, reader.opened.len()), (Sync::On, 1));
    reader.sync = Sync::Connected;
    assert!(home.idle(&mut reader));
    assert!(shows("Connected"));
    assert!(home.input(Input::Tap(1), &mut reader));
    assert_eq!((reader.sync, reader.opened.len()), (Sync::Off, 1));
    assert!(shows("Sync"));
}

#[test]
fn a_bad_grid_is_found() {
    let found = |draw: fn(&mut Page)| {
        let mut page = Page::default();
        draw(&mut page);
        page.problems().join("\n")
    };
    assert_eq!(found(|page| page.touchable(Rect::new(24, 54, 99, 96), 0)), "");
    assert!(found(|page| page.stroke(Rect::new(10, 54, 99, 96), 1, 0)).contains("outside"));
    assert!(found(|page| page.touchable(Rect::new(24, 54, 99, 40), 0)).contains("finger"));
    assert!(
        found(|page| {
            page.text(Rect::new(24, 54, 200, 24), "One", Style::new(Font::Body));
            page.text(Rect::new(24, 70, 200, 24), "Two", Style::new(Font::Body));
        })
        .contains("on top")
    );
    assert!(
        found(|page| {
            page.text(Rect::new(24, 54, 200, 24), "One", Style::new(Font::Body));
            page.text(Rect::new(27, 90, 200, 24), "Two", Style::new(Font::Body));
        })
        .contains("almost in line")
    );
    assert!(
        found(|page| {
            for x in [24, 135, 252] {
                page.touchable(Rect::new(x, 54, 99, 96), 0);
            }
        })
        .contains("uneven")
    );
}
