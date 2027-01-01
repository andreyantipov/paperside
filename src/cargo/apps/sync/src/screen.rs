//! Whether a phone is connected, and the two codes for its camera while none is. Both are there all the time, since a
//! phone that has left the network needs the first one again, and Picco cannot tell.

use std::sync::{Mutex, PoisonError};

use paperside_ui::canvas::{Canvas, Font, Rect, Style};
use paperside_ui::input::button::Button;
use paperside_ui::layout::notice::Notice;
use paperside_ui::navigation::page::page;
use paperside_ui::tokens::{sizes, spacing};

/// The iPhone keeps the app under the address where it was opened, so it is one that never changes.
const ADDRESS: &str = "http://paperside.local";
/// A code of this length has 33 squares on each side. With a whole number of pixels for each, it fills its place.
const CODE: i16 = 33 * spacing::XS;

/// The one that Picco opens itself.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Network {
    pub name: String,
    pub password: String,
}

/// How things are between Picco and a phone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Link {
    Off,
    /// It takes a moment to open the network.
    Starting,
    Ready(Network),
    /// The app is there.
    Connected,
}

pub trait Device {
    fn link(&mut self) -> Link;
    fn turn(&mut self, on: bool);
    fn close(&mut self);
}

/// Input and drawing come from different tasks.
pub struct Screen {
    link: Mutex<Link>,
}

/// What a touch means.
const DONE: usize = 0;
const TURN: usize = 1;

/// These characters mean something in the code of a network.
fn escape(text: &str) -> String {
    text.chars().flat_map(|c| r#"\;,:""#.contains(c).then_some('\\').into_iter().chain([c])).collect()
}

impl Screen {
    pub fn new(device: &mut dyn Device) -> Self {
        Self { link: Mutex::new(device.link()) }
    }

    fn link(&self) -> Link {
        self.link.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }

    /// Looks how things are. Returns whether the screen must be drawn again.
    pub fn update(&self, device: &mut dyn Device) -> bool {
        let next = device.link();
        let mut shown = self.link.lock().unwrap_or_else(PoisonError::into_inner);
        let changed = *shown != next;
        *shown = next;
        changed
    }

    /// Returns whether the screen must be drawn again.
    pub fn touch(&self, value: usize, device: &mut dyn Device) -> bool {
        match value {
            DONE => device.close(),
            TURN => device.turn(self.link() == Link::Off),
            _ => {}
        }
        value == TURN && self.update(device)
    }

    pub fn draw(&self, canvas: &mut dyn Canvas, screen: Rect) {
        let link = self.link();
        let area = page(screen);
        let bottom = Rect::new(area.x, area.bottom() - sizes::TOUCH, area.width, sizes::TOUCH);
        let turn = if link == Link::Off { "Turn On" } else { "Turn Off" };
        for (place, (title, value)) in bottom.columns(2, spacing::S).zip([(turn, TURN), ("Done", DONE)]) {
            Button { title, value }.draw(canvas, place);
        }
        let space = Rect { height: bottom.y - spacing::L - area.y, ..area };
        let (title, text) = match link {
            Link::Off => ("Sync is off", "Turn it on to connect your phone"),
            Link::Starting => ("One moment", "Sync is starting"),
            Link::Connected => ("Connected", "Your books are in sync"),
            Link::Ready(network) => return draw_codes(canvas, space, &network),
        };
        Notice { title, text }.draw(canvas, space);
    }
}

fn draw_codes(canvas: &mut dyn Canvas, space: Rect, Network { name, password }: &Network) {
    // As far from each other as it goes, so that the camera sees one at a time.
    let row = (space.height - spacing::XXL) / 2;
    let code = format!("WIFI:T:WPA;S:{};P:{};;", escape(name), escape(password));
    let first = Rect { height: row, ..space };
    draw_step(canvas, first, "1. Connect", "Scan to join the network of Picco", &code, &[name, password]);
    let second = Rect { y: space.bottom() - row, height: row, ..space };
    draw_step(canvas, second, "2. Open", "Then scan this one to get the app", ADDRESS, &["paperside.local"]);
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
