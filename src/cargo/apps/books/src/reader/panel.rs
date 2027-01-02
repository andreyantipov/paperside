//! What lies over the page: the contents, and how the text looks. Both come from the menu of the app.

use super::{Book, Cover, Entry, Reader, Scene, Setting};
use paperside_ui::app::BACK;
use paperside_ui::canvas::{Canvas, Rect};
use paperside_ui::collection::rows::Rows;
use paperside_ui::input::stepper::Stepper;
use paperside_ui::layout::{
    list::{End, Row},
    notice::Notice,
};
use paperside_ui::navigation::{page::page, window::NEXT, window::Window};
use paperside_ui::presentation::menu::{Hanging, Item};
use paperside_ui::tokens::{sizes, spacing};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Panel {
    None,
    /// The page with this line is shown.
    Contents(usize),
    Text,
}

/// What a touch means. The lines of the contents follow.
const CLOSE: usize = 0;
/// Two for each setting: less and more.
const CHANGE: usize = 1;
const ENTRY: usize = CHANGE + 2 * SETTINGS.len();

const SETTINGS: [(Setting, &str); 3] =
    [(Setting::Size, "Size"), (Setting::Spacing, "Spacing"), (Setting::Margins, "Margins")];

/// What a line of the menu does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Deed {
    Contents,
    Text,
    /// To where a link was followed.
    Return,
    Leave,
}

impl Panel {
    pub const fn cover(self) -> Cover {
        match self {
            Self::None => Cover::Nothing,
            Self::Text => Cover::Part,
            Self::Contents(_) => Cover::Everything,
        }
    }

    /// `rows` is how many lines a page has.
    pub fn turn(&mut self, forward: bool, rows: usize, book: &mut dyn Book) -> bool {
        let Self::Contents(line) = self else { return false };
        let pages = book.count_entries().div_ceil(rows).max(1);
        *line = (*line / rows + if forward { 1 } else { pages - 1 }) % pages * rows;
        pages > 1
    }
}

pub fn menu(reader: &Reader) -> Vec<(Item, Deed)> {
    let mut items = vec![(Item::new("Contents"), Deed::Contents), (Item::new("Text"), Deed::Text)];
    if !reader.way_back.is_empty() {
        items.push((Item::new("Go Back"), Deed::Return));
    }
    items.push((Item::new("All Books").apart(), Deed::Leave));
    items
}

pub fn choose(reader: &mut Reader, line: usize, book: &mut dyn Book) -> bool {
    let Some((_, deed)) = menu(reader).get(line).cloned() else { return false };
    match deed {
        Deed::Contents => {
            reader.panel = Panel::Contents(book.entry_of(reader.chapter, reader.page).unwrap_or(0));
        }
        Deed::Text => reader.panel = Panel::Text,
        Deed::Return => {
            reader.panel = Panel::None;
            reader.go_back(book);
        }
        Deed::Leave => {
            book.leave();
            return false;
        }
    }
    true
}

pub fn press(reader: &mut Reader, value: usize, book: &mut dyn Book) -> bool {
    match value {
        CLOSE | BACK => reader.panel = Panel::None,
        NEXT => return reader.turn_panel(true, book),
        CHANGE..ENTRY => {
            let Some((setting, _)) = SETTINGS.get((value - CHANGE) / 2) else { return false };
            // The pages of the chapter are made for the old value.
            reader.lay_out_again(book);
            book.change(*setting, (value - CHANGE) % 2 == 1);
        }
        _ => {
            let Entry { chapter, anchor, .. } = book.entry(value - ENTRY);
            reader.panel = Panel::None;
            if chapter < reader.chapters {
                reader.go_to(chapter, anchor, book);
            }
        }
    }
    true
}

pub fn draw(reader: &mut Reader, canvas: &mut dyn Canvas, screen: Rect, book: &mut dyn Book) {
    if reader.scene == Scene::Failed && reader.panel.cover() != Cover::Everything {
        let text = "Turn the page to go on with the next one";
        Notice { title: "This chapter cannot be shown", text }.draw(canvas, page(screen));
    }
    match reader.panel {
        Panel::None => {}
        Panel::Contents(line) => draw_contents(reader, line, canvas, screen, book),
        Panel::Text => draw_text(canvas, screen, book),
    }
}

fn draw_text(canvas: &mut dyn Canvas, screen: Rect, book: &mut dyn Book) {
    let count = SETTINGS.len() as i16;
    let width = (page(screen).right() - Hanging::NAME).min(6 * sizes::TOUCH);
    let plate =
        Hanging { x: Hanging::NAME, close: CLOSE }.draw(canvas, screen, width, count * sizes::ROW + 2 * spacing::XS);
    for (at, (setting, title)) in SETTINGS.into_iter().enumerate() {
        let value = book.setting(setting);
        let value = if setting == Setting::Spacing { format!("{value}%") } else { value.to_string() };
        let y = plate.y + spacing::XS + at as i16 * sizes::ROW + (sizes::ROW - sizes::TOUCH) / 2;
        let row = Rect::new(plate.x + Hanging::PADDING, y, width - 2 * Hanging::PADDING, sizes::TOUCH);
        Stepper { title, text: &value, value: CHANGE + 2 * at }.draw(canvas, row);
    }
}

fn draw_contents(reader: &mut Reader, line: usize, canvas: &mut dyn Canvas, screen: Rect, book: &mut dyn Book) {
    let count = book.count_entries();
    let mut window = Window::new("Contents");
    let area = window.content(screen);
    reader.rows = usize::from((area.height / sizes::ROW).max(1).unsigned_abs());
    let rows = Rows::new(count, reader.rows, reader.rows).at(line / reader.rows);
    window.label = rows.label();
    window.draw(canvas, screen);
    if count == 0 {
        Notice { title: "No contents", text: "This book does not have any" }.draw(canvas, area);
        return;
    }
    let current = book.entry_of(reader.chapter, reader.page);
    for (at, line) in rows.shown().enumerate() {
        let Entry { title, level, .. } = book.entry(line);
        let row = Rect { y: area.y + at as i16 * sizes::ROW, height: sizes::ROW, ..area };
        let end = if current == Some(line) { End::Tick } else { End::Nothing };
        Row { title: &title, level, end, value: ENTRY + line, ..Row::default() }.draw(canvas, row);
    }
}
