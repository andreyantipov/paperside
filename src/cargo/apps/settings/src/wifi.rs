//! Which networks there are, and the one that Picco is in. The passwords stay with the device.

use paperside_ui::app::Input;
use paperside_ui::canvas::{Canvas, Icon, Rect};
use paperside_ui::collection::options::{Answer, Deed, Options};
use paperside_ui::collection::rows::{Moved, Rows};
use paperside_ui::layout::notice::Notice;
use paperside_ui::navigation::window::{Content, Window};

use crate::lines::{self, Ending, Line, MOST};
use crate::live::{ACTION, Live};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Network {
    pub name: String,
    pub is_locked: bool,
}

/// The radio of the device. All of it returns at once.
pub trait Radio {
    /// In milliseconds since the start.
    fn now(&self) -> u32;
    /// Begins to look around. `false` if that is not possible now.
    fn look(&mut self) -> bool;
    /// What it has found, the strongest first. Nothing while it still looks.
    fn seen(&mut self) -> Option<Vec<Network>>;
    fn joined(&self) -> Option<String>;
    /// Without a password it takes the one that it keeps.
    fn join(&mut self, name: &str, password: Option<&str>);
    fn has_failed(&self) -> bool;
    fn give_up(&mut self);
    fn knows(&self, name: &str) -> bool;
    fn keep(&mut self, name: &str, password: &str);
    fn forget(&mut self, name: &str);
    /// Opens the keyboard.
    fn ask(&mut self, title: &str);
    /// What was written there, once.
    fn typed(&mut self) -> Option<String>;
    fn close(&mut self);
}

const JOIN_TIME: u32 = 15_000;
/// For so long the radio can still speak of the last one.
const SETTLE_TIME: u32 = 1_000;
/// The radio can be busy with a network that it has just lost.
const LOOK_TIME: u32 = 5_000;

const FORGET: [Deed<'_>; 1] = [Deed::asks("Forget", "Forget this network?", "Picco no longer joins it")];

/// One network that Picco tries to get into.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Attempt {
    name: String,
    password: Option<String>,
    since: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Progress {
    Looking,
    Joining,
    Joined,
    /// It is in none, and tries nothing.
    Alone,
}

/// Looks around and gets into a network, for every page that needs one.
#[derive(Debug, Default)]
pub struct Joining {
    /// Nothing before it has looked for the first time.
    found: Option<Vec<Network>>,
    looks: bool,
    since: u32,
    attempt: Option<Attempt>,
    failed: Option<String>,
}

impl Joining {
    pub fn look(&mut self, radio: &mut dyn Radio) {
        self.since = radio.now();
        self.looks = true;
        self.attempt = None;
        self.failed = None;
        radio.look();
    }

    fn join(&mut self, name: &str, password: Option<String>, radio: &mut dyn Radio) {
        radio.join(name, password.as_deref());
        self.failed = None;
        self.attempt = Some(Attempt { name: name.into(), password, since: radio.now() });
    }

    pub fn update(&mut self, radio: &mut dyn Radio) -> Progress {
        if self.looks {
            let Some(mut found) = radio.seen() else { return Progress::Looking };
            if found.is_empty() && radio.now().wrapping_sub(self.since) < LOOK_TIME {
                radio.look();
                return Progress::Looking;
            }
            self.looks = false;
            // Those that it knows come first, and each name once.
            let mut names = Vec::new();
            found.retain(|network| {
                let is_new = !network.name.is_empty() && !names.contains(&network.name);
                names.push(network.name.clone());
                is_new
            });
            found.sort_by_key(|network| !radio.knows(&network.name));
            let known = found.first().filter(|network| radio.knows(&network.name)).map(|network| network.name.clone());
            self.found = Some(found);
            if let Some(name) = known.filter(|_| radio.joined().is_none()) {
                self.join(&name, None, radio);
            }
        }
        if let Some(Attempt { name, password, since }) = &self.attempt {
            let waited = radio.now().wrapping_sub(*since);
            if radio.joined().as_deref() == Some(name) {
                radio.keep(name, password.as_deref().unwrap_or_default());
                self.attempt = None;
            } else if waited > JOIN_TIME || (waited > SETTLE_TIME && radio.has_failed()) {
                radio.give_up();
                self.failed = Some(name.clone());
                self.attempt = None;
            } else {
                return Progress::Joining;
            }
        }
        if radio.joined().is_some() { Progress::Joined } else { Progress::Alone }
    }
}

enum Asked {
    Name,
    /// For this network.
    Password(String),
}

pub struct Wifi<R> {
    radio: R,
    joining: Joining,
    lines: Vec<Line>,
    rows: Rows,
    asked: Option<Asked>,
    options: Option<(usize, Options)>,
}

impl<R: Radio> Wifi<R> {
    pub fn new(radio: R) -> Self {
        let (joining, rows) = (Joining::default(), Rows::new(0, MOST, MOST));
        let mut wifi = Self { radio, joining, lines: Vec::new(), rows, asked: None, options: None };
        wifi.joining.look(&mut wifi.radio);
        wifi
    }

    fn line(&self, network: &Network, joined: Option<&str>) -> Line {
        let Network { name, .. } = network;
        let ending = if joined == Some(name) {
            Ending::Tick
        } else if self.joining.attempt.as_ref().is_some_and(|attempt| attempt.name == *name) {
            Ending::Word("Joining".into())
        } else if self.joining.failed.as_ref() == Some(name) {
            Ending::Word("No Answer".into())
        } else {
            Ending::Nothing
        };
        Line { holds: self.radio.knows(name), ..Line::new(name.clone(), ending) }
    }

    /// Returns whether anything is different now.
    fn refresh(&mut self) -> bool {
        let Some(found) = &self.joining.found else { return false };
        let joined = self.radio.joined();
        let mut lines: Vec<Line> = found.iter().map(|network| self.line(network, joined.as_deref())).collect();
        lines.push(Line::new("Other", Ending::Forward("".into())));
        if lines.len() != self.rows.count() {
            self.rows = Rows::new(lines.len(), MOST, MOST).at(self.rows.page());
        }
        let is_new = lines != self.lines;
        self.lines = lines;
        is_new
    }

    fn network(&self, line: usize) -> Option<&Network> {
        self.joining.found.as_ref()?.get(line)
    }

    fn ask(&mut self, asked: Asked) {
        self.radio.ask(if matches!(asked, Asked::Name) { "Name of the network" } else { "Password" });
        self.asked = Some(asked);
    }

    fn choose(&mut self, line: usize) -> bool {
        let Some(Network { name, is_locked }) = self.network(line).cloned() else {
            if line + 1 == self.lines.len() {
                self.ask(Asked::Name);
            }
            return false;
        };
        if self.radio.joined().as_ref() == Some(&name) {
            return false;
        }
        // The password that it knows can be an old one.
        let is_wrong = self.joining.failed.as_ref() == Some(&name);
        if is_locked && (is_wrong || !self.radio.knows(&name)) {
            self.ask(Asked::Password(name));
            return false;
        }
        self.joining.join(&name, None, &mut self.radio);
        self.refresh()
    }

    fn typed(&mut self) -> bool {
        let (Some(text), Some(asked)) = (self.radio.typed(), self.asked.take()) else {
            return false;
        };
        match asked {
            Asked::Name if text.is_empty() => return false,
            Asked::Name => {
                let others = self.joining.found.get_or_insert_default();
                if !others.iter().any(|network| network.name == text) {
                    others.insert(0, Network { name: text.clone(), is_locked: true });
                }
                self.ask(Asked::Password(text));
            }
            Asked::Password(name) => self.joining.join(&name, Some(text), &mut self.radio),
        }
        self.refresh()
    }

    fn forget(&mut self, line: usize) {
        if let Some(Network { name, .. }) = self.network(line).cloned() {
            if self.radio.joined().as_ref() == Some(&name) {
                self.radio.give_up();
            }
            self.radio.forget(&name);
        }
        self.refresh();
    }
}

impl<R: Radio> Live for Wifi<R> {
    fn input(&mut self, input: Input) -> bool {
        if input == Input::Typed {
            return self.typed();
        }
        if let Some((line, options)) = self.options {
            let answer = options.input(input, &FORGET);
            self.options = if let Answer::Open(next) = answer { Some((line, next)) } else { None };
            if let Answer::Do(_) = answer {
                self.forget(line);
            }
            return answer != Answer::Open(options);
        }
        match self.rows.input(input) {
            Moved::Yes => return true,
            Moved::Stays => return false,
            Moved::Chosen(line) => return self.choose(line),
            Moved::No => {}
        }
        match input {
            Input::Tap(ACTION) => {
                self.joining = Joining::default();
                self.joining.look(&mut self.radio);
                true
            }
            Input::Tap(line) => self.choose(line),
            Input::Hold(line) if self.lines.get(line).is_some_and(|line| line.holds) => {
                self.options = Some((line, Options::default()));
                true
            }
            Input::Back => {
                self.radio.close();
                false
            }
            _ => false,
        }
    }

    fn poll(&mut self) -> bool {
        // What an open menu is about must stay where it is.
        if self.options.is_some() {
            return false;
        }
        self.joining.update(&mut self.radio);
        self.refresh()
    }
}

impl<R: Radio> Content for Wifi<R> {
    fn window(&self) -> Window {
        let found = self.joining.found.is_some();
        Window {
            action: found.then_some((Icon::Refresh, ACTION)),
            label: self.rows.label().filter(|_| found),
            covered: self.options.is_some(),
            ..Window::new("Wi-Fi")
        }
    }

    fn draw(&self, canvas: &mut dyn Canvas, area: Rect) {
        if self.joining.found.is_none() {
            return Notice { title: "Looking around", text: "The networks come in a moment" }.draw(canvas, area);
        }
        lines::draw(self.lines.iter(), &self.rows, canvas, area);
    }

    fn draw_over(&self, canvas: &mut dyn Canvas, screen: Rect) {
        if let Some((line, options)) = self.options {
            let area = self.window().content(screen);
            options.draw(canvas, screen, lines::place(line, &self.rows, area), &FORGET);
        }
    }
}
