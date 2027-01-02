use std::sync::{Mutex, MutexGuard, PoisonError};

use paperside_ui::app::Input;
use paperside_ui::canvas::{Canvas, Icon, Rect};
use paperside_ui::collection::rows::{Moved, Rows};
use paperside_ui::layout::list::{End, Row};
use paperside_ui::navigation::window::{Content, Window};

use crate::choices::{Leads, PAGES, Place, Setting};

pub trait Device {
    /// Which of its choices it is, or nothing if Picco does without it.
    fn value(&mut self, setting: Setting) -> Option<usize>;
    fn set(&mut self, setting: Setting, choice: usize);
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
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Deed {
    Nothing,
    Show(Page),
    Open(Place),
    /// And back to the page that led here, if there is one.
    Set(Setting, usize, Option<usize>),
}

#[derive(Clone, Debug)]
enum Ending {
    Nothing,
    Tick,
    Text(String),
    Forward(&'static str),
    Switch(bool),
}

#[derive(Clone, Debug)]
struct Line {
    title: &'static str,
    icon: Option<Icon>,
    ending: Ending,
    deed: Deed,
}

#[derive(Default)]
struct State {
    page: Page,
    lines: Vec<Line>,
    rows: Rows,
}

/// Input and drawing come from different tasks.
pub struct Screen {
    state: Mutex<State>,
}

/// As many as fit below a title, on a screen that stands.
const MOST: usize = 8;

fn leading(title: &'static str, icon: Option<Icon>, word: &'static str, deed: Deed) -> Line {
    Line { title, icon, ending: Ending::Forward(word), deed }
}

fn line_of(setting: Setting, page: usize, device: &mut dyn Device) -> Option<Line> {
    let value = device.value(setting)?;
    let title = setting.title();
    Some(if setting.is_switch() {
        let on = value != 0;
        let deed = Deed::Set(setting, usize::from(!on), None);
        Line { title, icon: None, ending: Ending::Switch(on), deed }
    } else {
        let word = setting.choices().get(value).copied().unwrap_or_default();
        leading(title, None, word, Deed::Show(Page::Choices(setting, page)))
    })
}

fn lines(page: Page, device: &mut dyn Device) -> Vec<Line> {
    match page {
        Page::First => {
            let mut lines = Vec::new();
            for (at, (title, icon, leads)) in PAGES.into_iter().enumerate() {
                let deed = match leads {
                    Leads::Place(place) if !device.has(place) => continue,
                    Leads::Place(place) => Deed::Open(place),
                    _ => Deed::Show(Page::Of(at)),
                };
                lines.push(leading(title, Some(icon), "", deed));
            }
            lines
        }
        Page::Of(at) => {
            let (place, settings) = match PAGES[at].2 {
                Leads::Group(settings) => (None, settings),
                Leads::Reading(place, settings) => (Some(place), settings),
                Leads::Place(_) => return Vec::new(),
                Leads::About => {
                    let line =
                        |(title, text)| Line { title, icon: None, ending: Ending::Text(text), deed: Deed::Nothing };
                    return device.about().into_iter().map(line).collect();
                }
            };
            let place = place.map(|place| leading("Font", None, "", Deed::Open(place)));
            let settings = settings.iter().filter_map(|setting| line_of(*setting, at, device));
            place.into_iter().chain(settings).collect()
        }
        Page::Choices(setting, back) => {
            let now = device.value(setting);
            let line = |(at, title): (usize, &&'static str)| Line {
                title,
                icon: None,
                ending: if now == Some(at) { Ending::Tick } else { Ending::Nothing },
                deed: Deed::Set(setting, at, Some(back)),
            };
            setting.choices().iter().enumerate().map(line).collect()
        }
    }
}

impl State {
    /// The buttons stay where they are if it is the same page.
    fn show(&mut self, page: Page, device: &mut dyn Device) {
        self.lines = lines(page, device);
        if page != self.page || self.rows.count() != self.lines.len() {
            self.rows = Rows::new(self.lines.len(), MOST, MOST);
        }
        self.page = page;
    }

    /// Returns whether the screen must be drawn again.
    fn act(&mut self, line: usize, device: &mut dyn Device) -> bool {
        let Some(deed) = self.lines.get(line).map(|line| line.deed) else { return false };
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
        }
        true
    }

    fn title(&self) -> Option<&'static str> {
        match self.page {
            Page::First => None,
            Page::Of(at) => Some(PAGES[at].0),
            Page::Choices(setting, _) => Some(setting.title()),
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
            (Input::Back, Page::Choices(_, back)) => Page::Of(back),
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
        // A screen that is turned has room for fewer of them.
        for (at, line) in state.rows.shown().enumerate() {
            let place = Rect { y: area.y + at as i16 * Row::HEIGHT, height: Row::HEIGHT, ..area };
            let Line { title, icon, ending, .. } = &state.lines[line];
            let end = match ending {
                Ending::Nothing => End::Nothing,
                Ending::Tick => End::Tick,
                Ending::Text(text) => End::Text(text),
                Ending::Forward(word) => End::Forward(word),
                Ending::Switch(on) => End::Switch(*on),
            };
            let focus = state.rows.cursor() == Some(line);
            Row { title, icon: *icon, level: 0, end, focus, value: line }.draw(canvas, place);
        }
    }
}
