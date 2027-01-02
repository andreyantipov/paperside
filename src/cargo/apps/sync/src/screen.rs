//! How a phone gets here, one step at a time. Each step is over by itself once the phone has done it, so there is nothing
//! to press, and the last one says that the phone is there.

use std::sync::{Mutex, PoisonError};

use paperside_ui::app::Input;
use paperside_ui::canvas::{Canvas, Font, Rect, Style};
use paperside_ui::input::button::Button;
use paperside_ui::input::switch::Switch;
use paperside_ui::layout::{line::Line, notice::Notice};
use paperside_ui::navigation::window::{Content, Window};
use paperside_ui::tokens::{sizes, spacing};

/// A code of this length has 33 squares on each side. With a whole number of pixels for each, it fills its place.
const CODE: i16 = 33 * spacing::S / 2;

/// What lets a phone in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Invitation {
    /// Where the app is, and how it knows this Picco.
    pub address: String,
    /// The network that Picco opens itself.
    pub network: String,
    pub password: String,
}

/// How things are between Picco and a phone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Link {
    Off,
    /// It takes a moment to open the network.
    Starting,
    /// No phone is in the network.
    Alone(Invitation),
    /// One is, but without the app.
    Joined(Invitation),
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
    /// The step that somebody has turned to.
    step: Option<Step>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    Install,
    Join,
}

/// Input and drawing come from different tasks.
pub struct Screen {
    state: Mutex<State>,
}

/// What a touch means.
const TURN: usize = 0;
const INSTALL: usize = 1;
const JOIN: usize = 2;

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

    fn show(&self, step: Step) -> bool {
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        let changed = state.shown().is_some_and(|(shown, _)| shown != step);
        if changed {
            state.step = Some(step);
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
            Input::Tap(INSTALL) | Input::Turn { forward: false } => self.show(Step::Install),
            Input::Tap(JOIN) | Input::Turn { forward: true } => self.show(Step::Join),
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
        Window::default()
    }

    fn draw(&self, canvas: &mut dyn Canvas, area: Rect) {
        let state = self.state();
        let bottom = Rect::new(area.x, area.bottom() - sizes::TOUCH, area.width, sizes::TOUCH);
        Switch { title: "Sync with a Phone", on: state.link != Link::Off, value: TURN }.draw(canvas, bottom);
        let line = Rect { y: bottom.y - spacing::S, ..area };
        Line.draw(canvas, line);
        let space = Rect { height: line.y - spacing::L - area.y, ..area };
        if let Some((step, invitation)) = state.shown() {
            // Who is in the network has done both, and only has to open the app.
            let is_ready = matches!(state.link, Link::Joined(_)) && step == Step::Install;
            return draw_step(canvas, space, step, invitation, is_ready);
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
    fn shown(&self) -> Option<(Step, &Invitation)> {
        let (Link::Alone(invitation) | Link::Joined(invitation)) = &self.link else { return None };
        Some((self.step.unwrap_or(Step::Install), invitation))
    }
}

/// One code in the middle, around it what it is for, and below it the way to the other one.
fn draw_step(canvas: &mut dyn Canvas, area: Rect, step: Step, invitation: &Invitation, is_ready: bool) {
    let Invitation { address, network, password } = invitation;
    let join = format!("WIFI:T:WPA;S:{};P:{};;", escape(network), escape(password));
    let (title, text, code, other) = match step {
        Step::Install if is_ready => {
            ("Open Paperside", "Tap it on your phone, or get it with this code", address, ("Wi-Fi Code", JOIN))
        }
        Step::Install => ("1. Get the app", "Point your phone's camera at this code", address, ("Next", JOIN)),
        Step::Join => ("2. Connect", "Scan this one, too, if you are not at home", &join, ("Back", INSTALL)),
    };
    let button = Rect { y: area.bottom() - sizes::TOUCH, height: sizes::TOUCH, ..area };
    Button { title: other.0, value: other.1 }.draw(canvas, button);
    let area = Rect { height: button.y - spacing::L - area.y, ..area };
    let title_style = Style::new(Font::Title).bold().centered().lines(2);
    let text_style = Style::new(Font::Body).centered().lines(2);
    let height = canvas.text_height(title, title_style, area.width)
        + spacing::XS
        + canvas.text_height(text, text_style, area.width)
        + spacing::XL
        + CODE;
    let y = area.y + (area.height - height) / 2;
    let y = canvas.paragraph(area.x, y, area.width, title, title_style) + spacing::XS;
    let y = canvas.paragraph(area.x, y, area.width, text, text_style) + spacing::XL;
    canvas.code(Rect::new(area.x + (area.width - CODE) / 2, y, CODE, CODE), code);
}
