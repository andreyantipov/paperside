//! What Picco starts with, and where every way out of an app leads: the apps by their names, and the dock below them.
//! A long touch of an app shows what can be done with it.

use std::ops::Range;
use std::sync::{Mutex, MutexGuard, PoisonError};

use paperside_ui::app::{App, Input};
use paperside_ui::canvas::{Canvas, Rect};
use paperside_ui::layout::line::Line;
use paperside_ui::navigation::{app_icon::AppIcon, dock::Dock, page::page};
use paperside_ui::presentation::menu::Menu;
use paperside_ui::status::message::Message;
use paperside_ui::tokens::spacing;

/// What a touch means while there is a menu. Its lines follow.
const CLOSE: usize = 0;
const ITEM: usize = 1;

pub trait Launcher {
    fn apps(&mut self) -> Vec<App>;
    /// The ids of those in the dock, in their order.
    fn dock(&mut self) -> Vec<String>;
    fn set_dock(&mut self, ids: &[String]);
    /// The ids of those on the desktop, as somebody has put them. What is new is not among them.
    fn order(&mut self) -> Vec<String>;
    fn set_order(&mut self, ids: &[String]);
    fn open_app(&mut self, id: &str);
    /// Does one of the actions of an app.
    fn act(&mut self, id: &str, action: usize);
}

struct State {
    /// Each app is there once: first those on the desktop, then those in the dock. The value of a touch is its place.
    apps: Vec<App>,
    docked: usize,
    /// The app that the buttons are on. Touch needs no cursor, so there is none before a button is pressed.
    cursor: Option<usize>,
    /// The app whose menu is there.
    menu: Option<usize>,
    /// The app that gets another place. The next touch says which.
    moving: Option<usize>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Item {
    Pin,
    Unpin,
    Move,
    Action(usize),
}

/// Input and drawing come from different tasks.
pub struct Desktop {
    state: Mutex<State>,
}

impl State {
    /// What does not fit into the dock stays on the desktop.
    fn new(launcher: &mut dyn Launcher) -> Self {
        let (mut apps, dock) = (launcher.apps(), launcher.dock());
        let in_dock = dock.iter().filter_map(|id| apps.iter().find(|app| app.id == *id));
        let docked: Vec<App> = in_dock.take(Dock::MOST).cloned().collect();
        apps.retain(|app| !docked.contains(app));
        let order = launcher.order();
        apps.sort_by_key(|app| order.iter().position(|id| app.id == *id).unwrap_or(order.len()));
        let count = docked.len();
        apps.extend(docked);
        Self { apps, docked: count, cursor: None, menu: None, moving: None }
    }

    fn on_desktop(&self) -> usize {
        self.apps.len() - self.docked
    }

    /// Those beside which this one stands: in the dock, or on the desktop.
    fn row(&self, at: usize) -> Range<usize> {
        let border = self.on_desktop();
        if at < border { 0..border } else { border..self.apps.len() }
    }

    fn ids(&self, row: Range<usize>) -> Vec<String> {
        self.apps[row].iter().map(|app| app.id.to_string()).collect()
    }

    /// The others make room for it.
    fn put(&self, from: usize, to: usize, launcher: &mut dyn Launcher) {
        let row = self.row(from);
        let (start, in_dock) = (row.start, row.start == self.on_desktop());
        let mut ids = self.ids(row);
        let id = ids.remove(from - start);
        ids.insert(to - start, id);
        if in_dock { launcher.set_dock(&ids) } else { launcher.set_order(&ids) }
    }

    fn items(&self, at: usize) -> Vec<(Item, &str)> {
        let actions = self.apps[at].actions.iter().enumerate().map(|(at, name)| (Item::Action(at), name.as_str()));
        let pin = if at < self.on_desktop() {
            (self.docked < Dock::MOST).then_some((Item::Pin, "Pin"))
        } else {
            // The dock never gets empty.
            (self.docked > 1).then_some((Item::Unpin, "Unpin"))
        };
        let order = (self.row(at).len() > 1).then_some((Item::Move, "Move"));
        actions.chain(order).chain(pin).collect()
    }

    fn choose(&mut self, at: usize, item: Item, launcher: &mut dyn Launcher) {
        let id = self.apps[at].id.clone();
        let mut dock = self.ids(self.on_desktop()..self.apps.len());
        match item {
            Item::Action(action) => launcher.act(&id, action),
            Item::Move => self.moving = Some(at),
            Item::Pin => {
                dock.push(id.into_owned());
                launcher.set_dock(&dock);
            }
            Item::Unpin => {
                dock.retain(|other| *other != id);
                launcher.set_dock(&dock);
            }
        }
    }
}

impl Desktop {
    pub fn new(launcher: &mut dyn Launcher) -> Self {
        Self { state: Mutex::new(State::new(launcher)) }
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Returns whether the screen must be drawn again.
    pub fn input(&self, input: Input, launcher: &mut dyn Launcher) -> bool {
        let mut state = self.state();
        if let Some(at) = state.menu {
            let item = match input {
                Input::Tap(value @ ITEM..) => state.items(at).get(value - ITEM).map(|(item, _)| *item),
                Input::Tap(CLOSE) | Input::Back => None,
                // What the menu is about may be gone.
                Input::Changed => None,
                _ => return false,
            };
            state.menu = None;
            if let Some(item) = item {
                state.choose(at, item, launcher);
            }
            if item.is_some_and(|item| item != Item::Move) || input == Input::Changed {
                *state = State::new(launcher);
            }
            return true;
        }
        if let Some(from) = state.moving {
            let row = state.row(from);
            let to = match input {
                Input::Tap(value) | Input::Hold(value) => Some(value),
                Input::Confirm => state.cursor,
                Input::Next | Input::Previous => {
                    let (at, count) = (state.cursor.unwrap_or(from) - row.start, row.len());
                    let step = if input == Input::Next { 1 } else { count - 1 };
                    state.cursor = Some(row.start + (at + step) % count);
                    return true;
                }
                Input::Back | Input::Changed => None,
                Input::Turn { .. } | Input::Action(_) | Input::Typed => return false,
            };
            if let Some(to) = to.filter(|to| *to != from && row.contains(to)) {
                state.put(from, to, launcher);
            }
            *state = State::new(launcher);
            return true;
        }
        let count = state.apps.len();
        let chosen = match input {
            Input::Tap(value) => Some(value),
            Input::Hold(value) => {
                let has_menu = value < count && !state.items(value).is_empty();
                state.menu = has_menu.then_some(value);
                return has_menu;
            }
            Input::Confirm => state.cursor,
            Input::Next => {
                state.cursor = Some(state.cursor.map_or(0, |at| (at + 1) % count));
                return true;
            }
            Input::Previous => {
                state.cursor = Some(state.cursor.unwrap_or(0).checked_sub(1).unwrap_or(count - 1));
                return true;
            }
            Input::Changed => {
                *state = State::new(launcher);
                return true;
            }
            Input::Turn { .. } | Input::Back | Input::Action(_) | Input::Typed => None,
        };
        if let Some(app) = chosen.and_then(|at| state.apps.get(at)) {
            launcher.open_app(&app.id);
        }
        false
    }

    pub fn draw(&self, canvas: &mut dyn Canvas, screen: Rect) {
        let state = self.state();
        canvas.pattern(screen);
        Line.draw(canvas, screen);
        let area = page(screen);
        let (apps, docked) = state.apps.split_at(state.on_desktop());
        let marked = state.menu.or(state.cursor).or(state.moving);
        // Under a menu there is nothing to touch, and what moves stays where it is: in the dock, or on the desktop.
        let row = state.moving.map_or(0..state.apps.len(), |at| state.row(at));
        let touch = |at: usize| (state.menu.is_none() && row.contains(&at)).then_some(at);
        let mut chosen = None;
        for (at, app) in apps.iter().enumerate() {
            let x = area.x + (at % AppIcon::COLUMNS) as i16 * AppIcon::step(area.width);
            let y = area.y + (at / AppIcon::COLUMNS) as i16 * (AppIcon::HEIGHT + spacing::L);
            let place = Rect::new(x, y, AppIcon::TILE, AppIcon::HEIGHT);
            AppIcon { app, value: touch(at), focus: marked == Some(at) }.draw(canvas, place);
            if state.menu == Some(at) {
                chosen = Some(place);
            }
        }
        if !docked.is_empty() {
            let in_dock = |at: Option<usize>| at.and_then(|at| at.checked_sub(apps.len()));
            let dock = Dock { apps: docked, value: touch(apps.len()), focus: in_dock(marked) };
            dock.draw(canvas, screen);
            // The menu stands beside the whole dock.
            let plate = dock.plate(screen);
            let around = |at| Rect { y: plate.y, height: plate.height, ..dock.tile(at, screen) };
            chosen = chosen.or(in_dock(state.menu).map(around));
        }
        if state.moving.is_some() {
            Message("Touch its new place").draw(canvas, screen);
        }
        if let (Some(at), Some(tile)) = (state.menu, chosen) {
            let items = state.items(at);
            let items: Vec<&str> = items.iter().map(|(_, name)| *name).collect();
            Menu { items: &items, apart: None, value: ITEM, close: CLOSE }.draw(canvas, screen, tile);
        }
    }
}
