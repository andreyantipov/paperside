//! Whether there is a newer Paperside, if Picco can reach the internet by itself. A phone brings it as well.

use paperside_ui::app::Input;
use paperside_ui::canvas::{Canvas, Rect};
use paperside_ui::input::button::Button;
use paperside_ui::layout::notice::Notice;
use paperside_ui::navigation::window::{Content, Window};
use paperside_ui::tokens::sizes;

use crate::live::{ACTION, Live};
use crate::wifi::{Joining, Progress, Radio};

pub trait Updater: Radio {
    /// The one that runs.
    fn version(&self) -> String;
    /// Asks for the newest one, which takes a few seconds.
    fn ask_newest(&mut self);
    /// Shows how far it is, and starts again with it. There is an answer only if it did not work.
    fn install(&mut self);
    /// Once for each of the two.
    fn answer(&mut self) -> Option<Answer>;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Answer {
    /// This one is the newest.
    Newest,
    Newer(String),
    /// What went wrong.
    Trouble(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum State {
    Looking,
    Asking,
    Installing(String),
    Newest,
    Found(String),
    Failed(String),
}

pub struct Update<U> {
    updater: U,
    joining: Joining,
    state: State,
}

impl<U: Updater> Update<U> {
    pub fn new(updater: U) -> Self {
        let mut update = Self { updater, joining: Joining::default(), state: State::Looking };
        update.start();
        update
    }

    fn start(&mut self) {
        self.state = State::Looking;
        self.joining.look(&mut self.updater);
    }
}

impl<U: Updater> Live for Update<U> {
    fn input(&mut self, input: Input) -> bool {
        match (input, &self.state) {
            (Input::Back, _) => {
                self.updater.close();
                return false;
            }
            (Input::Tap(ACTION) | Input::Confirm, State::Found(version)) => {
                self.state = State::Installing(version.clone());
                self.updater.install();
            }
            (Input::Tap(ACTION) | Input::Confirm, State::Failed(_)) => self.start(),
            _ => return false,
        }
        true
    }

    fn poll(&mut self) -> bool {
        let next = match self.state {
            State::Looking => match self.joining.update(&mut self.updater) {
                Progress::Looking | Progress::Joining => return false,
                Progress::Joined => {
                    self.updater.ask_newest();
                    State::Asking
                }
                Progress::Alone => State::Failed("No known Wi-Fi is near. Your phone can update Picco as well.".into()),
            },
            State::Asking | State::Installing(_) => match self.updater.answer() {
                None => return false,
                Some(Answer::Newest) => State::Newest,
                Some(Answer::Newer(version)) => State::Found(version),
                Some(Answer::Trouble(why)) => State::Failed(why),
            },
            _ => return false,
        };
        self.state = next;
        true
    }
}

impl<U: Updater> Content for Update<U> {
    fn window(&self) -> Window {
        Window::new("Software Update")
    }

    fn draw(&self, canvas: &mut dyn Canvas, area: Rect) {
        let own = self.updater.version();
        let (version, text, button) = match &self.state {
            State::Looking | State::Asking => (&own, "Looking for a newer one", None),
            State::Installing(version) => (version, "It is on its way", None),
            State::Newest => (&own, "It is the newest one", None),
            State::Found(version) => (version, &*format!("Picco has {own}"), Some("Install")),
            State::Failed(why) => (&own, &**why, Some("Try Again")),
        };
        let row = Rect { y: area.bottom() - sizes::TOUCH, height: sizes::TOUCH, ..area };
        let above = Rect { height: row.y - area.y, ..area };
        Notice { title: &format!("Paperside {version}"), text }.draw(canvas, above);
        if let Some(title) = button {
            Button { title, value: ACTION }.draw(canvas, row);
        }
    }
}
