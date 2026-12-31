mod support;

use paperside_os::canvas::{Canvas, Font, Rect, Style};
use paperside_os::launcher::{Book, Input, Launcher, Place, Reader};
use support::{Page, SCREEN};

fn book(name: &str) -> Book {
    Book { path: format!("/{name}.epub"), title: name.into(), author: "Author".into() }
}

#[derive(Default)]
struct Fake {
    recent: Vec<Book>,
    library: Vec<Book>,
    covers: Vec<String>,
    opened: Vec<String>,
}

impl Reader for Fake {
    fn recent_books(&mut self, each: &mut dyn FnMut(Book) -> bool) {
        let _ = self.recent.iter().all(|book| each(book.clone()));
    }
    fn library_books(&mut self, each: &mut dyn FnMut(Book) -> bool) {
        let _ = self.library.iter().all(|book| each(book.clone()));
    }
    fn progress(&mut self, _: &str) -> Option<u8> {
        Some(42)
    }
    fn find_cover(&mut self, _: &str, _: i16) -> Option<String> {
        None
    }
    fn make_cover(&mut self, _: usize, path: &str, _: i16) -> Option<String> {
        self.covers.push(path.into());
        (path != "/b.epub").then(|| format!("{path}.bmp"))
    }
    fn open_book(&mut self, path: &str) {
        self.opened.push(path.into());
    }
    fn open_place(&mut self, place: Place) {
        self.opened.push(format!("{place:?}"));
    }
}

fn draw(launcher: &Launcher) -> Page {
    let mut page = Page::default();
    launcher.draw(&mut page, SCREEN);
    assert_eq!(page.problems(), [""; 0], "{:?}", page.texts);
    page
}

#[test]
fn fills_up_from_the_library_without_repeats() {
    let mut reader = Fake {
        recent: vec![book("a"), book("b")],
        library: vec![book("b"), book("c"), book("d"), book("e")],
        ..Fake::default()
    };
    let launcher = Launcher::new(&mut reader);
    let page = draw(&launcher);
    for text in ["Reading now", "42%", "a", "b", "c", "d"] {
        assert!(page.texts.iter().any(|t| t == text), "{text}: {:?}", page.texts);
    }
    assert!(!page.texts.iter().any(|t| t == "e"));
    assert_eq!(page.touch.len(), 8);
    for value in 0..8 {
        launcher.input(Input::Tap(value), &mut reader);
    }
    assert_eq!(reader.opened, ["/a.epub", "/b.epub", "/c.epub", "/d.epub", "Library", "Files", "Phone", "Settings"]);
}

#[test]
fn new_books_have_no_progress() {
    let mut reader = Fake { library: vec![book("a")], ..Fake::default() };
    let launcher = Launcher::new(&mut reader);
    let page = draw(&launcher);
    assert!(page.texts.contains(&"New".into()) && !page.texts.contains(&"42%".into()));
    launcher.input(Input::Back, &mut reader);
    assert!(reader.opened.is_empty());
}

#[test]
fn an_empty_card_still_leads_everywhere() {
    let mut reader = Fake::default();
    let launcher = Launcher::new(&mut reader);
    assert!(draw(&launcher).texts.contains(&"No books yet".into()));
    launcher.input(Input::Tap(2), &mut reader);
    launcher.input(Input::Tap(9), &mut reader);
    assert_eq!(reader.opened, ["Phone"]);
}

#[test]
fn buttons_move_around_in_a_circle() {
    let mut reader = Fake { recent: vec![book("a")], ..Fake::default() };
    let launcher = Launcher::new(&mut reader);
    launcher.input(Input::Confirm, &mut reader);
    assert!(reader.opened.is_empty());
    for step in [Input::Previous, Input::Confirm, Input::Next, Input::Confirm, Input::Back] {
        launcher.input(step, &mut reader);
        draw(&launcher);
    }
    assert_eq!(reader.opened, ["Settings", "/a.epub", "/a.epub"]);
}

#[test]
fn covers_come_one_at_a_time_and_only_once() {
    let mut reader = Fake { recent: vec![book("a"), book("b"), book("c")], ..Fake::default() };
    let launcher = Launcher::new(&mut reader);
    assert!(launcher.idle(&mut reader));
    assert_eq!(draw(&launcher).covers, ["/a.epub.bmp"]);
    assert!(launcher.idle(&mut reader));
    assert_eq!(draw(&launcher).covers, ["/a.epub.bmp", "/c.epub.bmp"]);
    assert!(!launcher.idle(&mut reader));
    assert_eq!(reader.covers, ["/a.epub", "/b.epub", "/c.epub"]);
}

#[test]
fn the_grid_holds_for_every_number_of_books_and_long_names() {
    let long = "The Life and Strange Surprizing Adventures of Robinson Crusoe, of York, Mariner ".repeat(3);
    for count in 0..=4 {
        let recent = (0..count).map(|at| Book { author: long.clone(), ..book(&format!("{at} {long}")) }).collect();
        let mut reader = Fake { recent, ..Fake::default() };
        let launcher = Launcher::new(&mut reader);
        for _ in 0..=count + 4 {
            draw(&launcher);
            launcher.input(Input::Next, &mut reader);
        }
        while launcher.idle(&mut reader) {
            draw(&launcher);
        }
    }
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
    assert!(found(|page| {
        page.text(Rect::new(24, 54, 200, 24), "One", Style::new(Font::Body));
        page.text(Rect::new(24, 70, 200, 24), "Two", Style::new(Font::Body));
    })
    .contains("on top"));
    assert!(found(|page| {
        page.text(Rect::new(24, 54, 200, 24), "One", Style::new(Font::Body));
        page.text(Rect::new(27, 90, 200, 24), "Two", Style::new(Font::Body));
    })
    .contains("almost in line"));
    assert!(found(|page| {
        for x in [24, 135, 252] {
            page.touchable(Rect::new(x, 54, 99, 96), 0);
        }
    })
    .contains("uneven"));
}
