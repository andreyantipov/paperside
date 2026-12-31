//! How an iPhone gets the app: two codes for its camera, one after the other. Later nobody needs this screen.

use std::sync::{Mutex, PoisonError};

use crate::canvas::{Canvas, Font, Rect, Style};
use crate::tokens::{sizes, spacing};
use crate::ui::input::button::Button;
use crate::ui::layout::notice::Notice;
use crate::ui::navigation::page::page;

/// The iPhone keeps the app under the address where it was opened, so it is one that never changes.
const ADDRESS: &str = "http://paperside.local";
const CODE: i16 = 48 * spacing::XS;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Step {
    /// It takes a moment after Picco wakes up.
    Start,
    /// Bluetooth and Wi-Fi do not fit into the memory together.
    Bluetooth,
    /// The iPhone is not in the network of Picco.
    Join { network: String, password: String },
    /// Both are in the same network. It has a name if it is not the one of Picco.
    Open { network: Option<String> },
}

/// Input and drawing come from different tasks.
pub struct Phone {
    step: Mutex<Step>,
}

/// These characters mean something in the code of a network.
fn escape(text: &str) -> String {
    text.chars().flat_map(|c| r#"\;,:""#.contains(c).then_some('\\').into_iter().chain([c])).collect()
}

impl Phone {
    pub const fn new(step: Step) -> Self {
        Self { step: Mutex::new(step) }
    }

    /// Returns whether the screen must be drawn again.
    pub fn update(&self, step: Step) -> bool {
        let mut shown = self.step.lock().unwrap_or_else(PoisonError::into_inner);
        let changed = *shown != step;
        *shown = step;
        changed
    }

    pub fn draw(&self, canvas: &mut dyn Canvas, screen: Rect) {
        let step = self.step.lock().unwrap_or_else(PoisonError::into_inner).clone();
        let area = page(screen);
        let done = Rect::new(area.x, area.bottom() - sizes::TOUCH, area.width, sizes::TOUCH);
        Button { title: "Done", value: 0 }.draw(canvas, done);
        let space = Rect { height: done.y - spacing::L - area.y, ..area };
        match step {
            Step::Start => Notice { title: "One moment", text: "Picco is looking for a network" }.draw(canvas, space),
            Step::Bluetooth => {
                Notice { title: "Bluetooth is on", text: "Turn it off in Settings to use the iPhone" }
                    .draw(canvas, space);
            }
            Step::Join { network, password } => {
                let code = format!("WIFI:T:WPA;S:{};P:{};;", escape(&network), escape(&password));
                let text = "Scan the code with the camera of your iPhone and tap Join";
                draw_step(canvas, space, "1. Connect", text, &code, &format!("{network}\n{password}"));
            }
            Step::Open { network } => {
                let text = "Scan this one too, and add the page to your Home Screen";
                let note = network.map_or_else(|| ADDRESS.into(), |name| format!("{ADDRESS}\nin {name}"));
                draw_step(canvas, space, "2. Get the app", text, ADDRESS, &note);
            }
        }
    }
}

fn draw_step(canvas: &mut dyn Canvas, area: Rect, title: &str, text: &str, code: &str, note: &str) {
    let y = canvas.paragraph(area.x, area.y, area.width, title, Style::new(Font::Title).bold().centered());
    let body = Style::new(Font::Body).centered().lines(3);
    let y = canvas.paragraph(area.x, y + spacing::S, area.width, text, body);
    let side = Rect::new(area.x + (area.width - CODE) / 2, y + spacing::XL, CODE, CODE);
    canvas.code(side, code);
    let mut y = side.bottom() + spacing::XL;
    for line in note.lines() {
        y = canvas.paragraph(area.x, y, area.width, line, Style::new(Font::Body).centered()) + spacing::XS;
    }
}
