//! What Picco shows once Sync is turned on: two codes for the camera of a phone. Both are there all the time, since a
//! phone that has left the network needs the first one again, and Picco cannot tell. A phone that has the app comes by
//! itself, and then the screen closes.

use std::sync::{Mutex, PoisonError};

use crate::canvas::{Canvas, Font, Rect, Style};
use crate::tokens::{sizes, spacing};
use crate::ui::input::button::Button;
use crate::ui::layout::notice::Notice;
use crate::ui::navigation::page::page;

/// The iPhone keeps the app under the address where it was opened, so it is one that never changes.
const ADDRESS: &str = "http://paperside.local";
const CODE: i16 = 36 * spacing::XS;

/// The one that Picco opens itself.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Network {
    pub name: String,
    pub password: String,
}

/// Input and drawing come from different tasks.
pub struct Phone {
    /// It takes a moment to open.
    network: Mutex<Option<Network>>,
}

/// These characters mean something in the code of a network.
fn escape(text: &str) -> String {
    text.chars().flat_map(|c| r#"\;,:""#.contains(c).then_some('\\').into_iter().chain([c])).collect()
}

impl Phone {
    pub const fn new(network: Option<Network>) -> Self {
        Self { network: Mutex::new(network) }
    }

    /// Returns whether the screen must be drawn again.
    pub fn update(&self, network: Option<Network>) -> bool {
        let mut shown = self.network.lock().unwrap_or_else(PoisonError::into_inner);
        let changed = *shown != network;
        *shown = network;
        changed
    }

    pub fn draw(&self, canvas: &mut dyn Canvas, screen: Rect) {
        let network = self.network.lock().unwrap_or_else(PoisonError::into_inner).clone();
        let area = page(screen);
        let done = Rect::new(area.x, area.bottom() - sizes::TOUCH, area.width, sizes::TOUCH);
        Button { title: "Done", value: 0 }.draw(canvas, done);
        let space = Rect { height: done.y - spacing::L - area.y, ..area };
        let Some(Network { name, password }) = network else {
            Notice { title: "One moment", text: "Sync is starting" }.draw(canvas, space);
            return;
        };
        // As far from each other as it goes, so that the camera sees one at a time.
        let row = (space.height - spacing::XXL) / 2;
        let code = format!("WIFI:T:WPA;S:{};P:{};;", escape(&name), escape(&password));
        let first = Rect { height: row, ..space };
        draw_step(canvas, first, "1. Connect", "Scan to join the network of Picco", &code, &[&name, &password]);
        let second = Rect { y: space.bottom() - row, height: row, ..space };
        draw_step(canvas, second, "2. Open", "Then scan this one to get the app", ADDRESS, &["paperside.local"]);
    }
}

/// The code, and beside it what it is for.
fn draw_step(canvas: &mut dyn Canvas, area: Rect, title: &str, text: &str, code: &str, notes: &[&str]) {
    let top = area.y + (area.height - CODE) / 2;
    canvas.code(Rect::new(area.x, top, CODE, CODE), code);
    let left = area.x + CODE + spacing::L;
    let width = area.right() - left;
    let y = canvas.paragraph(left, top, width, title, Style::new(Font::Title).bold());
    let mut y = canvas.paragraph(left, y + spacing::S, width, text, Style::new(Font::Body).lines(4)) + spacing::L;
    for note in notes {
        y = canvas.paragraph(left, y, width, note, Style::new(Font::Footnote).lines(2)) + spacing::XS;
    }
}
