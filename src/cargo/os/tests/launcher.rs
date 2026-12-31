use paperside_os::canvas::{Canvas, Icon, Rect, Style};
use paperside_os::launcher::{Book, Input, Launcher, Place, Reader};

const SCREEN: Rect = Rect::new(24, 54, 432, 722);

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

/// Remembers what was drawn and fails on anything outside the screen.
#[derive(Default)]
struct Page {
    texts: Vec<String>,
    covers: Vec<String>,
    touch: Vec<(Rect, usize)>,
}

fn check(area: Rect) {
    let inside = area.x >= SCREEN.x - 6 && area.right() <= SCREEN.right() + 6;
    assert!(inside && area.y >= SCREEN.y - 6 && area.bottom() <= SCREEN.bottom() + 6, "{area:?}");
    assert!(area.width > 0 && area.height > 0, "{area:?}");
}

impl Canvas for Page {
    fn text(&mut self, area: Rect, text: &str, _: Style) {
        check(area);
        self.texts.push(text.into());
    }
    fn text_height(&mut self, text: &str, style: Style, width: i16) -> i16 {
        let lines = (text.chars().count() as i16 * 12 + width - 1) / width;
        24 * lines.clamp(1, style.lines.into())
    }
    fn stroke(&mut self, area: Rect, _: u8, _: u8) {
        check(area);
    }
    fn fill(&mut self, area: Rect, _: u8) {
        check(area);
    }
    fn icon(&mut self, _: Icon, x: i16, y: i16) {
        check(Rect::new(x, y, Icon::SIZE, Icon::SIZE));
    }
    fn cover(&mut self, _: usize, path: &str, area: Rect) -> bool {
        check(area);
        self.covers.push(path.into());
        true
    }
    fn touchable(&mut self, area: Rect, value: usize) {
        check(area);
        self.touch.push((area, value));
    }
}

fn draw(launcher: &Launcher) -> Page {
    let mut page = Page::default();
    launcher.draw(&mut page, SCREEN);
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
