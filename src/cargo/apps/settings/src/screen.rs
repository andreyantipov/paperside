use std::borrow::Cow;
use std::sync::{Mutex, MutexGuard, PoisonError};

use paperside_ui::app::Input;
use paperside_ui::canvas::{Canvas, Rect};
use paperside_ui::collection::rows::{Moved, Rows};
use paperside_ui::navigation::window::{Content, Window};

use crate::choices::{Leads, Long, PAGES, Place, Setting};
use crate::lines::{self, Ending, Line, MOST};

pub trait Device {
    /// Which of its choices it is, or nothing if Picco does without it.
    fn value(&mut self, setting: Setting) -> Option<usize>;
    fn set(&mut self, setting: Setting, choice: usize);
    /// Empty if Picco does without it.
    fn list(&mut self, long: Long) -> Vec<String>;
    fn chosen(&mut self, long: Long) -> usize;
    fn choose(&mut self, long: Long, at: usize);
    fn has(&mut self, place: Place) -> bool;
    /// It comes back to the page that is open now.
    fn open(&mut self, place: Place);
    /// What Picco is and how it is, each with its name.
    fn about(&mut self) -> Vec<(&'static str, String)>;
    fn close(&mut self);
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Page {
    #[default]
    First,
    /// One of `PAGES`.
    Of(usize),
    /// The choices of a setting, and the page that led there.
    Choices(Setting, usize),
    List(Long, usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Deed {
    Nothing,
    Show(Page),
    Open(Place),
    /// And back to the page that led here, if there is one.
    Set(Setting, usize, Option<usize>),
    Choose(Long, usize, usize),
}

#[derive(Default)]
struct State {
    page: Page,
    lines: Vec<(Line, Deed)>,
    rows: Rows,
}

/// Input and drawing come from different tasks.
pub struct Screen {
    state: Mutex<State>,
}

fn leading(title: &'static str, word: impl Into<Cow<'static, str>>, deed: Deed) -> (Line, Deed) {
    (Line::new(title, Ending::Forward(word.into())), deed)
}

const fn tick(is_chosen: bool) -> Ending {
    if is_chosen { Ending::Tick } else { Ending::Nothing }
}

fn line_of(setting: Setting, page: usize, device: &mut dyn Device) -> Option<(Line, Deed)> {
    let value = device.value(setting)?;
    let title = setting.title();
    Some(if setting.is_switch() {
        let on = value != 0;
        (Line::new(title, Ending::Switch(on)), Deed::Set(setting, usize::from(!on), None))
    } else {
        let word = setting.choices().get(value).copied().unwrap_or_default();
        leading(title, word, Deed::Show(Page::Choices(setting, page)))
    })
}

fn lines(page: Page, device: &mut dyn Device) -> Vec<(Line, Deed)> {
    match page {
        Page::First => {
            let mut lines = Vec::new();
            for (at, (title, icon, leads)) in PAGES.into_iter().enumerate() {
                let deed = match leads {
                    Leads::Place(place) if !device.has(place) => continue,
                    Leads::Under(long, _) if device.list(long).is_empty() => continue,
                    Leads::Place(place) => Deed::Open(place),
                    _ => Deed::Show(Page::Of(at)),
                };
                let (line, deed) = leading(title, "", deed);
                lines.push((Line { icon: Some(icon), ..line }, deed));
            }
            lines
        }
        Page::Of(at) => {
            let (long, settings) = match PAGES[at].2 {
                Leads::Group(settings) => (None, settings),
                Leads::Under(long, settings) => (Some(long), settings),
                Leads::Place(_) => return Vec::new(),
                Leads::About => {
                    let line = |(title, text)| (Line::new(title, Ending::Text(text)), Deed::Nothing);
                    return device.about().into_iter().map(line).collect();
                }
            };
            let long = long.map(|long| {
                let now = device.chosen(long);
                let word = device.list(long).into_iter().nth(now).unwrap_or_default();
                leading(long.title(), word, Deed::Show(Page::List(long, at)))
            });
            let settings = settings.iter().filter_map(|setting| line_of(*setting, at, device));
            long.into_iter().chain(settings).collect()
        }
        Page::Choices(setting, back) => {
            let now = device.value(setting);
            let line = |(at, title): (usize, &&'static str)| {
                (Line::new(*title, tick(now == Some(at))), Deed::Set(setting, at, Some(back)))
            };
            setting.choices().iter().enumerate().map(line).collect()
        }
        Page::List(long, back) => {
            let now = device.chosen(long);
            let line = |(at, title)| (Line::new(title, tick(now == at)), Deed::Choose(long, at, back));
            device.list(long).into_iter().enumerate().map(line).collect()
        }
    }
}

impl State {
    /// The buttons stay where they are if it is the same page.
    fn show(&mut self, page: Page, device: &mut dyn Device) {
        self.lines = lines(page, device);
        if page != self.page || self.rows.count() != self.lines.len() {
            let rows = Rows::new(self.lines.len(), MOST, MOST);
            // A long list opens where the chosen one is.
            let now = self.lines.iter().position(|(line, _)| line.ending == Ending::Tick);
            self.rows = rows.at(now.unwrap_or(0) / MOST);
        }
        self.page = page;
    }

    /// Returns whether the screen must be drawn again.
    fn act(&mut self, line: usize, device: &mut dyn Device) -> bool {
        let Some(deed) = self.lines.get(line).map(|(_, deed)| *deed) else { return false };
        match deed {
            Deed::Nothing => return false,
            Deed::Show(page) => self.show(page, device),
            Deed::Open(place) => {
                device.open(place);
                return false;
            }
            Deed::Set(setting, choice, back) => {
                device.set(setting, choice);
                self.show(back.map_or(self.page, Page::Of), device);
            }
            Deed::Choose(long, at, back) => {
                device.choose(long, at);
                self.show(Page::Of(back), device);
            }
        }
        true
    }

    fn title(&self) -> Option<&'static str> {
        match self.page {
            Page::First => None,
            Page::Of(at) => Some(PAGES[at].0),
            Page::Choices(setting, _) => Some(setting.title()),
            Page::List(long, _) => Some(long.title()),
        }
    }
}

impl Screen {
    pub fn new(device: &mut dyn Device) -> Self {
        let mut state = State::default();
        state.show(Page::First, device);
        Self { state: Mutex::new(state) }
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Returns whether the screen must be drawn again.
    pub fn input(&self, input: Input, device: &mut dyn Device) -> bool {
        let mut state = self.state();
        match state.rows.input(input) {
            Moved::Yes => return true,
            Moved::Stays => return false,
            Moved::Chosen(line) => return state.act(line, device),
            Moved::No => {}
        }
        let page = match (input, state.page) {
            (Input::Tap(line), _) => return state.act(line, device),
            // Something else may have changed it, such as a screen that was open.
            (Input::Changed, page) => page,
            (Input::Back, Page::Choices(_, back) | Page::List(_, back)) => Page::Of(back),
            (Input::Back, Page::Of(_)) => Page::First,
            (Input::Back, Page::First) => {
                device.close();
                return false;
            }
            _ => return false,
        };
        state.show(page, device);
        true
    }
}

impl Content for Screen {
    fn window(&self) -> Window {
        let state = self.state();
        let window = state.title().map_or_else(Window::default, Window::new);
        Window { label: state.rows.label(), ..window }
    }

    fn draw(&self, canvas: &mut dyn Canvas, area: Rect) {
        let state = self.state();
        lines::draw(state.lines.iter().map(|(line, _)| line), &state.rows, canvas, area);
    }
}
