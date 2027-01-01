//! What lies over the page: the ways out of it, the contents, and how the text looks.

use super::{Book, Cover, Entry, Reader, Scene, Setting};
use crate::canvas::{Canvas, Font, Rect, Style};
use crate::tokens::{sizes, spacing};
use crate::ui::input::{button::Button, stepper::Stepper};
use crate::ui::layout::{list::Row, notice::Notice};
use crate::ui::navigation::page::page;
use crate::ui::presentation::sheet::Sheet;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Panel {
    None,
    Controls,
    /// Which of its pages is shown.
    Contents(usize),
    Text,
}

/// What a touch means. The lines of the contents follow.
const CLOSE: usize = 0;
const LIBRARY: usize = 1;
const CONTENTS: usize = 2;
const TEXT: usize = 3;
const BACK: usize = 4;
const TURN: usize = 5;
/// Two for each setting: less and more.
const CHANGE: usize = 6;
const ENTRY: usize = CHANGE + 2 * SETTINGS.len();

const SETTINGS: [(Setting, &str); 3] =
    [(Setting::Size, "Text Size"), (Setting::Spacing, "Line Spacing"), (Setting::Margins, "Margins")];
const ROWS: usize = 9;

impl Panel {
    pub const fn cover(self) -> Cover {
        match self {
            Self::None => Cover::Nothing,
            Self::Controls | Self::Text => Cover::Part,
            Self::Contents(_) => Cover::Everything,
        }
    }

    pub fn turn(&mut self, forward: bool, book: &mut dyn Book) -> bool {
        let Self::Contents(at) = self else { return false };
        let pages = book.count_entries().div_ceil(ROWS).max(1);
        *at = (*at + if forward { 1 } else { pages - 1 }) % pages;
        pages > 1
    }
}

pub fn press(reader: &mut Reader, value: usize, book: &mut dyn Book) -> bool {
    match value {
        CLOSE => reader.panel = Panel::None,
        LIBRARY => {
            book.leave();
            return false;
        }
        CONTENTS => {
            let at = book.entry_of(reader.chapter, reader.page).unwrap_or(0);
            reader.panel = Panel::Contents(at / ROWS);
        }
        TEXT => reader.panel = Panel::Text,
        BACK => {
            reader.panel = Panel::None;
            reader.go_back(book);
        }
        TURN => return reader.panel.turn(true, book),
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

pub fn draw(reader: &Reader, canvas: &mut dyn Canvas, screen: Rect, book: &mut dyn Book) {
    if reader.scene == Scene::Failed && reader.panel.cover() != Cover::Everything {
        let text = "Turn the page to go on with the next one";
        Notice { title: "This chapter cannot be shown", text }.draw(canvas, page(screen));
    }
    match reader.panel {
        Panel::None => {}
        Panel::Controls => draw_controls(reader, canvas, screen, book),
        Panel::Contents(at) => draw_contents(reader, at, canvas, page(screen), book),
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
    let rows = 1 + i16::from(!reader.way_back.is_empty());
    let buttons = rows * sizes::TOUCH + (rows - 1) * spacing::S;
    let area = Sheet { close: CLOSE }.draw(canvas, screen, height + spacing::L + buttons);
    let mut y = canvas.paragraph(area.x, area.y, width, &title.0, title.1);
    for note in &notes {
        y = canvas.paragraph(area.x, y + spacing::XS, width, note, footnote);
    }
    let mut top = area.bottom() - buttons;
    if !reader.way_back.is_empty() {
        let back = Rect::new(area.x, top, width, sizes::TOUCH);
        Button { title: "Back to Where You Were", value: BACK }.draw(canvas, back);
        top += sizes::TOUCH + spacing::S;
    }
    let button = (width - 2 * spacing::S) / 3;
    for (at, (title, value)) in [("Library", LIBRARY), ("Contents", CONTENTS), ("Text", TEXT)].into_iter().enumerate() {
        let x = area.x + at as i16 * (button + spacing::S);
        Button { title, value }.draw(canvas, Rect::new(x, top, button, sizes::TOUCH));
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

fn draw_contents(reader: &Reader, at: usize, canvas: &mut dyn Canvas, area: Rect, book: &mut dyn Book) {
    let count = book.count_entries();
    let bottom = Rect::new(area.x, area.bottom() - sizes::TOUCH, area.width, sizes::TOUCH);
    let pages = count.div_ceil(ROWS);
    if pages > 1 {
        let third = (area.width - 2 * spacing::S) / 3;
        Button { title: "Done", value: CLOSE }.draw(canvas, Rect { width: third, ..bottom });
        let note = Style::new(Font::Body).centered();
        let text = format!("{} of {pages}", at + 1);
        let height = canvas.text_height(&text, note, third);
        let y = bottom.y + (bottom.height - height) / 2;
        canvas.text(Rect::new(bottom.x + third + spacing::S, y, third, height), &text, note);
        let next = Rect { x: bottom.right() - third, width: third, ..bottom };
        Button { title: "Next", value: TURN }.draw(canvas, next);
    } else {
        Button { title: "Done", value: CLOSE }.draw(canvas, bottom);
    }
    if count == 0 {
        let space = Rect { height: bottom.y - area.y, ..area };
        Notice { title: "No contents", text: "This book does not have any" }.draw(canvas, space);
        return;
    }
    let current = book.entry_of(reader.chapter, reader.page);
    let first = at * ROWS;
    for line in first..count.min(first + ROWS) {
        let Entry { title, level, .. } = book.entry(line);
        let y = area.y + (line - first) as i16 * sizes::TOUCH;
        let row = Rect::new(area.x, y, area.width, sizes::TOUCH);
        Row { title: &title, level, chosen: current == Some(line), value: ENTRY + line }.draw(canvas, row);
    }
}
