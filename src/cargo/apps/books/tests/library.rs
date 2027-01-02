use books_app::library::{Book, Library, Reader, View};
use paperside_ui::app::Input;
use paperside_ui::navigation::window::{NEXT, show};
use paperside_ui::presentation::menu::Item;
use paperside_ui::testing::{Page, SCREEN};

/// The values of a touch.
const CONNECT: usize = 0;
const BOOK: usize = 1;

fn book(name: &str) -> Book {
    Book { path: format!("/{name}.epub"), title: name.into(), author: "Author".into() }
}

fn books(names: impl IntoIterator<Item = usize>) -> Vec<Book> {
    names.into_iter().map(|name| book(&name.to_string())).collect()
}

#[derive(Default)]
struct Fake {
    latest: Option<Book>,
    library: Vec<Book>,
    /// What the card has once it is looked through.
    found: Option<Vec<Book>>,
    /// Books that were read from the library.
    read: usize,
    covers: Vec<String>,
    opened: Vec<String>,
    view: View,
}

impl Reader for Fake {
    fn latest_book(&mut self) -> Option<Book> {
        self.latest.clone()
    }
    fn count_books(&mut self) -> usize {
        self.library.len()
    }
    fn row_of(&mut self, path: &str) -> Option<usize> {
        self.library.iter().position(|book| book.path == path)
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
    fn view(&mut self) -> View {
        self.view
    }
    fn set_view(&mut self, view: View) {
        self.view = view;
    }
    fn start_over(&mut self, path: &str) {
        self.opened.push(format!("the beginning of {path}"));
    }
    fn delete_book(&mut self, path: &str) {
        self.library.retain(|book| book.path != path);
        self.latest.take_if(|book| book.path == path);
    }
    fn open_book(&mut self, path: &str) {
        self.opened.push(path.into());
    }
    fn connect_phone(&mut self) {
        self.opened.push("a phone".into());
    }
    fn close(&mut self) {
        self.opened.push("the desktop".into());
    }
}

fn draw(library: &Library) -> Page {
    let mut page = Page::default();
    show(library, &mut page, SCREEN);
    assert_eq!(page.problems(), [""; 0], "{:?}", page.texts);
    page
}

/// The lines of the menu.
const COVERS: usize = 0;
const LIST: usize = 1;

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
fn the_book_that_is_read_is_above_the_library() {
    let library = vec![book("a"), book("b"), book("c")];
    let mut reader = Fake { latest: Some(book("b")), library, ..Fake::default() };
    let library = Library::new(&mut reader);
    let page = draw(&library);
    // Each of them is there once.
    assert_eq!(page.texts.iter().filter(|text| *text == "42%").count(), 3);
    assert_eq!(page.touch.len(), 3);
    for value in 0..3 {
        library.input(Input::Tap(BOOK + value), &mut reader);
    }
    assert_eq!(reader.opened, ["/b.epub", "/a.epub", "/c.epub"]);
}

#[test]
fn every_book_is_on_one_page() {
    for count in [0, 1, 4, 5, 7, 8, 11, 12, 40] {
        for (view, latest) in [View::Covers, View::List]
            .into_iter()
            .flat_map(|view| [None, Some(book("3")), Some(book("gone"))].map(|latest| (view, latest)))
        {
            let above: Vec<_> = latest.iter().map(|book| book.path.clone()).collect();
            let mut reader = Fake { view, latest, library: books(0..count), ..Fake::default() };
            let others: Vec<_> = reader.library.iter().map(|book| book.path.clone()).collect();
            let others = others.into_iter().filter(|path| !above.contains(path));
            let expected: Vec<_> = above.iter().cloned().chain(others).collect();
            let library = Library::new(&mut reader);
            loop {
                draw(&library);
                for value in 0..expected.len() {
                    library.input(Input::Tap(BOOK + value), &mut reader);
                }
                if !library.input(FORWARD, &mut reader) {
                    break;
                }
            }
            assert_eq!(reader.opened, expected);
        }
    }
}

#[test]
fn only_the_books_of_the_page_are_read() {
    let mut reader = Fake { library: books(0..3000), ..Fake::default() };
    let library = Library::new(&mut reader);
    assert_eq!(reader.read, 7);
    library.input(FORWARD, &mut reader);
    assert_eq!(reader.read, 14);
    assert!(draw(&library).texts.contains(&"2 of 429".into()));
}

#[test]
fn pages_turn_both_ways_and_the_number_leads_on() {
    let mut reader = Fake { library: books(0..17), ..Fake::default() };
    let library = Library::new(&mut reader);
    let number = |library: &Library| draw(library).texts.into_iter().find(|text| text.contains(" of ")).unwrap();
    assert!(!library.input(BACKWARD, &mut reader));
    for (input, expected) in [
        (FORWARD, "2 of 3"),
        (FORWARD, "3 of 3"),
        (BACKWARD, "2 of 3"),
        (BACKWARD, "1 of 3"),
        (Input::Tap(NEXT), "2 of 3"),
        (Input::Tap(NEXT), "3 of 3"),
        (Input::Tap(NEXT), "1 of 3"),
    ] {
        assert!(library.input(input, &mut reader));
        assert_eq!(number(&library), expected);
    }
    assert!(reader.opened.is_empty());
}

#[test]
fn a_card_from_a_computer_is_looked_through_once() {
    let mut reader = Fake { library: vec![book("a")], found: Some(books(0..9)), ..Fake::default() };
    let library = Library::new(&mut reader);
    while library.idle(&mut reader) {
        draw(&library);
    }
    assert!(draw(&library).texts.contains(&"1 of 2".into()));
    reader.found = Some(vec![]);
    assert!(!library.idle(&mut reader));
}

#[test]
fn a_page_that_is_gone_becomes_the_last_one() {
    let mut reader = Fake { library: books(0..17), found: Some(books(0..9)), ..Fake::default() };
    let library = Library::new(&mut reader);
    library.input(FORWARD, &mut reader);
    library.input(FORWARD, &mut reader);
    while library.idle(&mut reader) {}
    assert!(draw(&library).texts.contains(&"2 of 2".into()));
}

#[test]
fn without_a_book_that_was_opened_there_is_only_the_library() {
    let mut reader = Fake { library: vec![book("a")], ..Fake::default() };
    let library = Library::new(&mut reader);
    // The letter on the cover comes before the title.
    assert_eq!(draw(&library).texts, ["All Books", "a", "a", "Author", "42%"]);
}

/// Touches these words, as a finger does.
fn choose(library: &Library, words: &str, reader: &mut Fake) {
    let (touch, page) = (draw(library).touched(words), draw(library).texts);
    let value = touch.unwrap_or_else(|| panic!("{words} cannot be touched among {page:?}"));
    assert!(library.input(Input::Tap(value), reader));
}

#[test]
fn a_long_touch_shows_what_can_be_done_with_a_book() {
    for view in [View::Covers, View::List] {
        let mut reader = Fake { view, latest: Some(book("3")), library: books(0..17), ..Fake::default() };
        let library = Library::new(&mut reader);
        for value in 0..6 {
            assert!(library.input(Input::Hold(BOOK + value), &mut reader));
            // Its lines, and what is above and below it. Nothing else can be touched by mistake.
            let touch = draw(&library).touch;
            assert!(touch.iter().filter(|(_, value)| *value != 0).count() == 2, "{touch:?}");
            choose(&library, "Delete", &mut reader);
            assert!(draw(&library).texts.contains(&"Delete this book?".into()));
            choose(&library, "Cancel", &mut reader);
        }
        assert_eq!(reader.library.len(), 17);

        library.input(Input::Hold(BOOK), &mut reader);
        choose(&library, "Start Over", &mut reader);
        assert_eq!(reader.opened, ["the beginning of /3.epub"]);

        library.input(Input::Hold(BOOK + 1), &mut reader);
        choose(&library, "Delete", &mut reader);
        choose(&library, "Delete", &mut reader);
        assert_eq!(reader.library, books(1..17));

        // A touch beside the menu only puts it away.
        library.input(Input::Hold(BOOK + 2), &mut reader);
        let close = draw(&library).touch[0].1;
        assert!(library.input(Input::Tap(close), &mut reader));
        assert_eq!(reader.opened.len(), 1);
        assert!(!library.input(Input::Hold(CONNECT), &mut reader));
    }
}

#[test]
fn an_empty_card_leads_to_a_phone() {
    let mut reader = Fake::default();
    let library = Library::new(&mut reader);
    let touch: Vec<_> = draw(&library).touch.into_iter().map(|(_, value)| value).collect();
    assert_eq!(touch, [CONNECT]);
    for input in [Input::Tap(CONNECT), Input::Next, Input::Confirm, Input::Tap(BOOK)] {
        library.input(input, &mut reader);
    }
    assert_eq!(reader.opened, ["a phone"]);
}

#[test]
fn buttons_go_through_all_pages_in_a_circle() {
    let mut reader = Fake { library: books(0..17), ..Fake::default() };
    let library = Library::new(&mut reader);
    library.input(Input::Confirm, &mut reader);
    library.input(Input::Previous, &mut reader);
    for _ in 0..18 {
        library.input(Input::Confirm, &mut reader);
        library.input(Input::Next, &mut reader);
        draw(&library);
    }
    let expected = [16].into_iter().chain(0..17).map(|name| format!("/{name}.epub"));
    assert_eq!(reader.opened, expected.collect::<Vec<_>>());
}

#[test]
fn the_way_back_leads_out_from_every_page() {
    let mut reader = Fake { library: books(0..17), ..Fake::default() };
    let library = Library::new(&mut reader);
    library.input(FORWARD, &mut reader);
    assert!(!library.input(Input::Back, &mut reader));
    assert_eq!(reader.opened, ["the desktop"]);
}

#[test]
fn covers_come_one_at_a_time_and_only_once() {
    let library = vec![book("b"), book("c")];
    let mut reader = Fake { latest: Some(book("a")), library, ..Fake::default() };
    let library = Library::new(&mut reader);
    assert!(library.idle(&mut reader));
    assert_eq!(draw(&library).covers, ["/a.epub.bmp"]);
    assert!(library.idle(&mut reader));
    assert_eq!(draw(&library).covers, ["/a.epub.bmp", "/c.epub.bmp"]);
    assert!(!library.idle(&mut reader));
    assert_eq!(reader.covers, ["/a.epub", "/b.epub", "/c.epub"]);
}

#[test]
fn the_grid_holds_for_every_number_of_books_and_long_names() {
    let long = "The Life and Strange Surprizing Adventures of Robinson Crusoe, of York, Mariner ".repeat(3);
    for count in 0..=17 {
        let library: Vec<_> =
            (0..count).map(|at| Book { author: long.clone(), ..book(&format!("{at} {long}")) }).collect();
        let view = if count % 2 == 0 { View::Covers } else { View::List };
        let mut reader = Fake { view, latest: library.last().cloned(), library, ..Fake::default() };
        let library = Library::new(&mut reader);
        for _ in 0..=count + 3 {
            draw(&library);
            library.input(Input::Next, &mut reader);
        }
        while library.idle(&mut reader) {
            draw(&library);
        }
    }
}

#[test]
fn a_list_without_covers_has_more_books_on_a_page() {
    let mut reader = Fake { library: books(0..20), ..Fake::default() };
    let library = Library::new(&mut reader);
    assert!(draw(&library).texts.contains(&"1 of 3".into()));
    assert_eq!(draw(&library).menu, [Item::new("Covers").chosen(true), Item::new("List")]);
    assert!(library.input(Input::Menu(LIST), &mut reader));
    while library.idle(&mut reader) {}
    assert_eq!((reader.view, reader.covers.len()), (View::List, 0));
    assert!(draw(&library).texts.contains(&"1 of 2".into()));
    library.input(Input::Menu(COVERS), &mut reader);
    assert_eq!(reader.view, View::Covers);
}
