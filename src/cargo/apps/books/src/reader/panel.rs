//! What lies over the page: where in the book it is, the contents, and how the text looks.

use super::{Book, Cover, Entry, Reader, Scene, Setting};
use paperside_ui::canvas::{Canvas, Font, Icon, Rect, Style};
use paperside_ui::input::{
    button::{Button, IconButton},
    stepper::Stepper,
};
use paperside_ui::layout::{list::Row, notice::Notice};
use paperside_ui::navigation::page::page;
use paperside_ui::presentation::sheet::Sheet;
use paperside_ui::tokens::{sizes, spacing};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Panel {
    None,
    Controls,
    /// The page with this line is shown.
    Contents(usize),
    Text,
}

/// What a touch means. The lines of the contents follow.
const CLOSE: usize = 0;
const CONTENTS: usize = 1;
const TEXT: usize = 2;
const BACK: usize = 3;
const TURN: usize = 4;
const HOME: usize = 5;
/// Two for each setting: less and more.
const CHANGE: usize = 6;
const ENTRY: usize = CHANGE + 2 * SETTINGS.len();

const SETTINGS: [(Setting, &str); 3] =
    [(Setting::Size, "Text Size"), (Setting::Spacing, "Line Spacing"), (Setting::Margins, "Margins")];

impl Panel {
    pub const fn cover(self) -> Cover {
        match self {
            Self::None => Cover::Nothing,
            Self::Controls | Self::Text => Cover::Part,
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

pub fn press(reader: &mut Reader, value: usize, book: &mut dyn Book) -> bool {
    match value {
        CLOSE => reader.panel = Panel::None,
        CONTENTS => {
            reader.panel = Panel::Contents(book.entry_of(reader.chapter, reader.page).unwrap_or(0));
        }
        TEXT => reader.panel = Panel::Text,
        BACK => {
            reader.panel = Panel::None;
            reader.go_back(book);
        }
        TURN => return reader.turn_panel(true, book),
        HOME => {
            book.go_home();
            return false;
        }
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
        Panel::Controls => draw_controls(reader, canvas, screen, book),
        Panel::Contents(line) => {
            let area = page(screen);
            reader.rows = usize::from(((area.height - sizes::TOUCH) / sizes::TOUCH).max(1).unsigned_abs());
            draw_contents(reader, line / reader.rows, canvas, area, book);
        }
        Panel::Text => draw_text(canvas, screen, book),
    }
}

fn draw_controls(reader: &Reader, canvas: &mut dyn Canvas, screen: Rect, book: &mut dyn Book) {
    let title = (book.title(), Style::new(Font::Body).bold());
    let mut note = book.entry_of(reader.chapter, reader.page).map(|at| book.entry(at).title).unwrap_or_default();
    if let Scene::Page { page, total, percent } = reader.scene {
        let about = format!("Page {} of {total} · {percent}%", page + 1);
        note = if note.is_empty() { about } else { format!("{note}\n{about}") };
    }
    let notes: Vec<&str> = note.lines().collect();
    let footnote = Style::new(Font::Footnote);
    let width = page(screen).width;
    let mut height = canvas.text_height(&title.0, title.1, width);
    for note in &notes {
        height += spacing::XS + canvas.text_height(note, footnote, width);
    }
    let way_back = if reader.way_back.is_empty() { 0 } else { sizes::TOUCH + spacing::S };
    let buttons = way_back + sizes::TOUCH;
    let area = Sheet { close: CLOSE }.draw(canvas, screen, height + spacing::L + buttons);
    let mut y = canvas.paragraph(area.x, area.y, width, &title.0, title.1);
    for note in &notes {
        y = canvas.paragraph(area.x, y + spacing::XS, width, note, footnote);
    }
    let top = area.bottom() - buttons;
    if !reader.way_back.is_empty() {
        let back = Rect::new(area.x, top, width, sizes::TOUCH);
        Button { title: "Back to Where You Were", value: BACK }.draw(canvas, back);
    }
    let row = Rect { y: top + way_back, height: sizes::TOUCH, ..area };
    let home = Rect { width: sizes::TOUCH, ..row };
    IconButton { icon: Icon::Home, value: HOME }.draw(canvas, home);
    let row = Rect { x: home.right() + spacing::S, width: row.right() - home.right() - spacing::S, ..row };
    for (place, (title, value)) in row.columns(2, spacing::S).zip([("Contents", CONTENTS), ("Text", TEXT)]) {
        Button { title, value }.draw(canvas, place);
    }
}

fn draw_text(canvas: &mut dyn Canvas, screen: Rect, book: &mut dyn Book) {
    let count = SETTINGS.len() as i16;
    let area = Sheet { close: CLOSE }.draw(canvas, screen, count * sizes::TOUCH + (count - 1) * spacing::S);
    for (at, (setting, title)) in SETTINGS.into_iter().enumerate() {
        let value = book.setting(setting);
        let value = if setting == Setting::Spacing { format!("{value}%") } else { value.to_string() };
        let row = Rect::new(area.x, area.y + at as i16 * (sizes::TOUCH + spacing::S), area.width, sizes::TOUCH);
        Stepper { title, text: &value, value: CHANGE + 2 * at }.draw(canvas, row);
    }
}

fn draw_contents(reader: &Reader, page: usize, canvas: &mut dyn Canvas, area: Rect, book: &mut dyn Book) {
    let count = book.count_entries();
    let bottom = Rect::new(area.x, area.bottom() - sizes::TOUCH, area.width, sizes::TOUCH);
    let pages = count.div_ceil(reader.rows);
    if pages > 1 {
        for (at, place) in (0..).zip(bottom.columns(3, spacing::S)) {
            match at {
                0 => Button { title: "Done", value: CLOSE }.draw(canvas, place),
                1 => {
                    let (text, style) = (format!("{} of {pages}", page + 1), Style::new(Font::Body).centered());
                    let height = canvas.text_height(&text, style, place.width);
                    let y = place.y + (place.height - height) / 2;
                    canvas.text(Rect { y, height, ..place }, &text, style);
                }
                _ => Button { title: "Next", value: TURN }.draw(canvas, place),
            }
        }
    } else {
        Button { title: "Done", value: CLOSE }.draw(canvas, bottom);
    }
    if count == 0 {
        let space = Rect { height: bottom.y - area.y, ..area };
        Notice { title: "No contents", text: "This book does not have any" }.draw(canvas, space);
        return;
    }
    let current = book.entry_of(reader.chapter, reader.page);
    let first = page * reader.rows;
    for line in first..count.min(first + reader.rows) {
        let Entry { title, level, .. } = book.entry(line);
        let y = area.y + (line - first) as i16 * sizes::TOUCH;
        let row = Rect::new(area.x, y, area.width, sizes::TOUCH);
        Row { title: &title, level, chosen: current == Some(line), value: ENTRY + line }.draw(canvas, row);
    }
}
