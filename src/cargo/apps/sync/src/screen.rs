//! How a phone gets here, one step at a time. Each step is over by itself once the phone has done it, so there is nothing
//! to press, and the last one says that the phone is there.

use std::sync::{Mutex, PoisonError};

use paperside_ui::app::Input;
use paperside_ui::canvas::{Canvas, Font, Rect, Style};
use paperside_ui::input::switch::Switch;
use paperside_ui::layout::{line::Line, notice::Notice};
use paperside_ui::navigation::window::{Content, Window};
use paperside_ui::tokens::{sizes, spacing};

/// The iPhone keeps the app under the address where it was opened, so it is one that never changes.
const ADDRESS: &str = "http://paperside.local";
/// A code of this length has 33 squares on each side. With a whole number of pixels for each, it fills its place.
const CODE: i16 = 33 * (spacing::XS + spacing::XXS);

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
    /// No phone is in the network.
    Alone(Network),
    /// One is, but without the app.
    Joined(Network),
    /// The app is there.
    Connected,
}

pub trait Device {
    fn link(&mut self) -> Link;
    fn turn(&mut self, on: bool);
    fn close(&mut self);
}

#[derive(Clone)]
struct State {
    link: Link,
    /// The step that somebody has turned to. Another phone than the one in the network needs the first one.
    step: Option<Step>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    Join,
    Open,
}

/// Input and drawing come from different tasks.
pub struct Screen {
    state: Mutex<State>,
}

/// What a touch means.
const TURN: usize = 0;

/// These characters mean something in the code of a network.
fn escape(text: &str) -> String {
    text.chars().flat_map(|c| r#"\;,:""#.contains(c).then_some('\\').into_iter().chain([c])).collect()
}

impl Screen {
    pub fn new(device: &mut dyn Device) -> Self {
        Self { state: Mutex::new(State { link: device.link(), step: None }) }
    }

    fn state(&self) -> State {
        self.state.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }

    /// Looks how things are. Returns whether the screen must be drawn again.
    pub fn update(&self, device: &mut dyn Device) -> bool {
        let link = device.link();
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        let changed = state.link != link;
        if changed {
            *state = State { link, step: None };
        }
        changed
    }

    /// Returns whether the screen must be drawn again.
    pub fn input(&self, input: Input, device: &mut dyn Device) -> bool {
        match input {
            Input::Tap(TURN) => {
                device.turn(self.state().link == Link::Off);
                self.update(device)
            }
            Input::Turn { forward } => {
                let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
                let step = if forward { Step::Open } else { Step::Join };
                let changed = state.shown().is_some_and(|(shown, _)| shown != step);
                if changed {
                    state.step = Some(step);
                }
                changed
            }
            Input::Back => {
                device.close();
                false
            }
            _ => false,
        }
    }
}

impl Content for Screen {
    fn window(&self) -> Window {
        Window::new("Sync")
    }

    fn draw(&self, canvas: &mut dyn Canvas, area: Rect) {
        let state = self.state();
        let bottom = Rect::new(area.x, area.bottom() - sizes::TOUCH, area.width, sizes::TOUCH);
        Switch { title: "Sync with a Phone", on: state.link != Link::Off, value: TURN }.draw(canvas, bottom);
        let line = Rect { y: bottom.y - spacing::S, ..area };
        Line.draw(canvas, line);
        let space = Rect { height: line.y - spacing::L - area.y, ..area };
        if let Some((step, network)) = state.shown() {
            return draw_step(canvas, space, step, network);
        }
        let (title, text) = match state.link {
            Link::Off => ("Sync is off", "Turn it on to connect your phone"),
            Link::Connected => ("Connected", "Books and places stay in sync"),
            _ => ("One moment", "Sync is starting"),
        };
        Notice { title, text }.draw(canvas, space);
    }
}

impl State {
    /// The step that is on the screen, if there is one.
    fn shown(&self) -> Option<(Step, &Network)> {
        let (step, network) = match &self.link {
            Link::Alone(network) => (Step::Join, network),
            Link::Joined(network) => (Step::Open, network),
            _ => return None,
        };
        Some((self.step.unwrap_or(step), network))
    }
}

/// One code in the middle, and around it what it is for.
fn draw_step(canvas: &mut dyn Canvas, area: Rect, step: Step, Network { name, password }: &Network) {
    let join = format!("WIFI:T:WPA;S:{};P:{};;", escape(name), escape(password));
    let (number, title, text, code, notes) = match step {
        Step::Join => {
            ("1 of 2", "Connect your phone", "Point its camera at this code", &*join, [name, password.as_str()])
        }
        Step::Open => {
            ("2 of 2", "Open Paperside", "Tap it on your phone, or get it here", ADDRESS, ["paperside.local", ""])
        }
    };
    let footnote = Style::new(Font::Footnote).centered();
    let texts = [
        (number, footnote, spacing::XS),
        (title, Style::new(Font::Title).bold().centered().lines(2), spacing::XS),
        (text, Style::new(Font::Body).centered().lines(2), spacing::XL),
    ];
    let notes = notes.iter().filter(|note| !note.is_empty());
    let mut height = CODE + spacing::L - spacing::XS;
    for (text, style, gap) in texts {
        height += canvas.text_height(text, style, area.width) + gap;
    }
    for note in notes.clone() {
        height += canvas.text_height(note, footnote.lines(2), area.width) + spacing::XS;
    }
    let mut y = area.y + (area.height - height) / 2;
    for (text, style, gap) in texts {
        y = canvas.paragraph(area.x, y, area.width, text, style) + gap;
    }
    canvas.code(Rect::new(area.x + (area.width - CODE) / 2, y, CODE, CODE), code);
    y += CODE + spacing::L;
    for note in notes {
        y = canvas.paragraph(area.x, y, area.width, note, footnote.lines(2)) + spacing::XS;
    }
}
