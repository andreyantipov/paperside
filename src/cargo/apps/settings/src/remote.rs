//! A remote that turns the pages, and what its keys do.

use paperside_ui::app::Input;
use paperside_ui::canvas::{Canvas, Rect};
use paperside_ui::collection::options::{Answer, Deed, Options};
use paperside_ui::collection::rows::{Moved, Rows};
use paperside_ui::layout::{list::Row, notice::Notice};
use paperside_ui::navigation::window::{Content, Window};

use crate::lines::{self, Ending, Line, MOST};
use crate::live::Live;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Peer {
    pub address: String,
    pub name: String,
}

/// How things are with it now.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct State {
    pub on: bool,
    /// The radio did not start.
    pub has_failed: bool,
    /// The address of the one that turns the pages.
    pub linked: Option<String>,
    pub is_linking: bool,
    /// Those that belong to Picco.
    pub own: Vec<Peer>,
    /// Those that are near.
    pub near: Vec<Peer>,
}

/// What a key can do, in the order of the device.
pub const KEYS: [&str; 6] = ["Next Page", "Previous Page", "Next Chapter", "Previous Chapter", "Menu", "Back"];

/// Something that the keys of the linked one did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Event {
    pub code: u32,
    pub is_down: bool,
    /// In milliseconds, by a clock of its own.
    pub at: u32,
    /// What was let go is no key: the remote says this while it rests.
    pub is_rest: bool,
}

pub trait Remotes {
    /// Looks for more of them while none turns the pages.
    fn state(&mut self) -> State;
    fn turn(&mut self, on: bool);
    fn link(&mut self, peer: &Peer);
    fn forget(&mut self, address: &str);
    /// Which key of the linked one does this, as it is called on the device.
    fn key(&mut self, key: usize) -> Option<String>;
    fn clear(&mut self, key: usize);
    /// From now on this key of the remote does it, if it is held or if it is not.
    fn teach(&mut self, key: usize, code: u32, is_held: bool);
    fn event(&mut self) -> Option<Event>;
    /// In milliseconds since the start.
    fn now(&self) -> u32;
    fn close(&mut self);
}

const FORGET: [Deed<'_>; 1] = [Deed::asks("Forget", "Forget this remote?", "It no longer turns pages")];
const CLEAR: [Deed<'_>; 1] = [Deed::new("Clear")];

/// As long as in the book.
const HELD: u32 = 700;
/// Some remotes never say that a key was let go.
const PATIENCE: u32 = 15_000;

/// It waits for the key of the remote that is to do this.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Lesson {
    key: usize,
    since: u32,
    /// Its code, and when it went down by the clock of the remote.
    pressed: Option<(u32, u32)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Does {
    Turn(bool),
    Keys,
    Link(Peer),
    Learn(usize),
}

pub struct Remote<R> {
    remotes: R,
    state: State,
    /// Whether it shows what the keys do.
    keys: bool,
    lesson: Option<Lesson>,
    lines: Vec<(Line, Does)>,
    rows: Rows,
    options: Option<(usize, Options)>,
}

impl<R: Remotes> Remote<R> {
    pub fn new(remotes: R) -> Self {
        let rows = Rows::new(0, MOST, MOST);
        let (state, lines) = (State::default(), Vec::new());
        let mut remote = Self { remotes, state, keys: false, lesson: None, lines, rows, options: None };
        remote.refresh();
        remote
    }

    fn lines(&mut self) -> Vec<(Line, Does)> {
        if self.keys {
            let line = |(at, title): (usize, &'static str)| {
                let key = self.remotes.key(at);
                let holds = key.is_some();
                let word = if self.lesson.is_some_and(|lesson| lesson.key == at) {
                    "Press a Key".into()
                } else {
                    key.map_or("Not Set".into(), Into::into)
                };
                (Line { holds, ..Line::new(title, Ending::Word(word)) }, Does::Learn(at))
            };
            return KEYS.into_iter().enumerate().map(line).collect();
        }
        let State { on, linked, is_linking, own, near, .. } = &self.state;
        let mut lines = vec![(Line::new("Remote", Ending::Switch(*on)), Does::Turn(!on))];
        if !on {
            return lines;
        }
        if linked.is_some() {
            lines.push((Line::new("Keys", Ending::Forward("".into())), Does::Keys));
        }
        for peer in own {
            let ending = if linked.as_ref() == Some(&peer.address) {
                Ending::Tick
            } else {
                Ending::Word(if *is_linking { "Linking" } else { "Known" }.into())
            };
            lines.push((Line { holds: true, ..Line::new(peer.name.clone(), ending) }, Does::Link(peer.clone())));
        }
        for peer in near.iter().filter(|peer| own.iter().all(|other| other.address != peer.address)) {
            lines.push((Line::new(peer.name.clone(), Ending::Word("New".into())), Does::Link(peer.clone())));
        }
        lines
    }

    /// Returns whether anything is different now.
    fn refresh(&mut self) -> bool {
        let state = self.remotes.state();
        let mut is_new = state != self.state;
        self.state = state;
        if self.keys && self.state.linked.is_none() {
            (self.keys, self.lesson) = (false, None);
        }
        let lines = self.lines();
        if lines.len() != self.rows.count() {
            self.rows = Rows::new(lines.len(), MOST, MOST).at(self.rows.page());
        }
        is_new |= lines != self.lines;
        self.lines = lines;
        is_new
    }

    fn show_keys(&mut self, keys: bool) -> bool {
        self.keys = keys;
        self.lesson = None;
        self.rows = Rows::new(0, MOST, MOST);
        self.refresh();
        true
    }

    fn act(&mut self, line: usize) -> bool {
        let Some((_, does)) = self.lines.get(line).cloned() else { return false };
        match does {
            Does::Turn(on) => self.remotes.turn(on),
            Does::Keys => return self.show_keys(true),
            Does::Link(peer) if self.state.linked.as_ref() == Some(&peer.address) => return false,
            Does::Link(peer) => self.remotes.link(&peer),
            Does::Learn(key) => {
                // What was pressed before is no answer.
                while self.remotes.event().is_some() {}
                self.lesson = Some(Lesson { key, since: self.remotes.now(), pressed: None });
            }
        }
        self.refresh()
    }

    fn learn(&mut self) {
        while let Some(Lesson { key, since, pressed }) = self.lesson {
            let now = self.remotes.now();
            match (self.remotes.event(), pressed) {
                (Some(Event { code, is_down: true, at, .. }), _) => {
                    self.lesson = Some(Lesson { key, since: now, pressed: Some((code, at)) });
                }
                (Some(Event { code, at, is_rest, .. }), Some((down, from))) if code == down => {
                    self.lesson = if is_rest { Some(Lesson { key, since, pressed: None }) } else { None };
                    if !is_rest {
                        self.remotes.teach(key, code, at.wrapping_sub(from) >= HELD);
                    }
                }
                (Some(_), _) => {}
                (None, _) if now.wrapping_sub(since) < PATIENCE => return,
                (None, pressed) => {
                    self.lesson = None;
                    if let Some((code, _)) = pressed {
                        self.remotes.teach(key, code, false);
                    }
                }
            }
        }
    }

    const fn deeds(&self) -> &'static [Deed<'static>] {
        if self.keys { &CLEAR } else { &FORGET }
    }
}

impl<R: Remotes> Live for Remote<R> {
    fn input(&mut self, input: Input) -> bool {
        if let Some((line, options)) = self.options {
            let answer = options.input(input, self.deeds());
            self.options = if let Answer::Open(next) = answer { Some((line, next)) } else { None };
            if let Answer::Do(_) = answer {
                match self.lines.get(line).map(|(_, does)| does.clone()) {
                    Some(Does::Link(peer)) => self.remotes.forget(&peer.address),
                    Some(Does::Learn(key)) => self.remotes.clear(key),
                    _ => {}
                }
                self.refresh();
            }
            return answer != Answer::Open(options);
        }
        match self.rows.input(input) {
            Moved::Yes => return true,
            Moved::Stays => return false,
            Moved::Chosen(line) => return self.act(line),
            Moved::No => {}
        }
        match input {
            Input::Tap(line) => self.act(line),
            Input::Hold(line) if self.lines.get(line).is_some_and(|(line, _)| line.holds) => {
                self.options = Some((line, Options::default()));
                true
            }
            Input::Back if self.keys => self.show_keys(false),
            Input::Back => {
                self.remotes.close();
                false
            }
            _ => false,
        }
    }

    fn poll(&mut self) -> bool {
        self.learn();
        // What an open menu is about must stay where it is.
        self.options.is_none() && self.refresh()
    }
}

impl<R: Remotes> Content for Remote<R> {
    fn window(&self) -> Window {
        let title = if self.keys { "Keys" } else { "Remote" };
        Window { label: self.rows.label(), covered: self.options.is_some(), ..Window::new(title) }
    }

    fn draw(&self, canvas: &mut dyn Canvas, area: Rect) {
        lines::draw(self.lines.iter().map(|(line, _)| line), &self.rows, canvas, area);
        if self.keys || self.lines.len() > 1 {
            return;
        }
        let (title, text) = match self.state {
            State { on: false, .. } => ("Turn pages from afar", "Sync rests while the remote is on"),
            State { has_failed: true, .. } => ("No Bluetooth", "Turn it off and on again"),
            _ => ("Looking for remotes", "Turn yours on, and hold it near"),
        };
        let y = area.y + Row::HEIGHT;
        Notice { title, text }.draw(canvas, Rect { y, height: area.bottom() - y, ..area });
    }

    fn draw_over(&self, canvas: &mut dyn Canvas, screen: Rect) {
        if let Some((line, options)) = self.options {
            let area = self.window().content(screen);
            options.draw(canvas, screen, lines::place(line, &self.rows, area), self.deeds());
        }
    }
}
