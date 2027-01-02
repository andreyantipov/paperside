//! What Picco starts with, and where every way out of an app leads: the apps by their names, and the dock below them.
//! A long touch of an app shows what can be done with it. If the finger goes on from there, it takes the app along.

use std::sync::{Mutex, MutexGuard, PoisonError};

use paperside_ui::app::{App, Input};
use paperside_ui::canvas::{Canvas, Rect};
use paperside_ui::navigation::{app_icon::AppIcon, dock::Dock};
use paperside_ui::presentation::menu::{Item, Menu};

/// What a touch means while there is a menu. Its lines follow.
const CLOSE: usize = 0;
const ITEM: usize = 1;

/// Where an app stands, which is the value of a touch on it as well: its cell on the desktop, or from here on its place
/// in the dock.
const DOCK: usize = 1000;

pub trait Launcher {
    fn apps(&mut self) -> Vec<App>;
    /// The ids of those in the dock, in their order.
    fn dock(&mut self) -> Vec<String>;
    fn set_dock(&mut self, ids: &[String]);
    /// The ids of those on the desktop, one for each cell. It is empty where there is none. What is new is not among
    /// them.
    fn cells(&mut self) -> Vec<String>;
    fn set_cells(&mut self, ids: &[String]);
    fn open_app(&mut self, id: &str);
    /// Does one of the actions of an app.
    fn act(&mut self, id: &str, action: usize);
}

/// Each app is there once.
#[derive(Clone, Default, PartialEq, Eq)]
struct Places {
    cells: Vec<Option<App>>,
    dock: Vec<App>,
}

/// An app that goes with the finger.
struct Lifted {
    app: App,
    /// The others, as they stand without it.
    others: Places,
    spot: usize,
}

#[derive(Default)]
struct State {
    places: Places,
    /// The app that the buttons are on. Touch needs no cursor, so there is none before a button is pressed.
    cursor: Option<usize>,
    /// The app whose menu is there.
    menu: Option<usize>,
    /// The app that the finger is on since a long touch.
    held: Option<usize>,
    lifted: Option<Lifted>,
    /// As it was drawn.
    screen: Option<Rect>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Deed {
    Pin,
    Unpin,
    Action(usize),
}

/// Input and drawing come from different tasks.
pub struct Desktop {
    state: Mutex<State>,
}

impl Places {
    /// What does not fit into the dock stays on the desktop.
    fn load(launcher: &mut dyn Launcher) -> Self {
        let mut apps = launcher.apps();
        let mut take = |id: &String| apps.iter().position(|app| app.id == *id).map(|at| apps.remove(at));
        let mut dock: Vec<App> = Vec::new();
        for id in launcher.dock() {
            if dock.len() < Dock::MOST {
                dock.extend(take(&id));
            }
        }
        let cells = launcher.cells().iter().map(take).collect();
        let mut places = Self { cells, dock };
        for app in apps {
            places.add(app);
        }
        places
    }

    /// Into the first cell that is free.
    fn add(&mut self, app: App) {
        match self.cells.iter_mut().find(|cell| cell.is_none()) {
            Some(cell) => *cell = Some(app),
            None => self.cells.push(Some(app)),
        }
    }

    fn app(&self, spot: usize) -> Option<&App> {
        spot.checked_sub(DOCK).map_or_else(|| self.cells.get(spot)?.as_ref(), |at| self.dock.get(at))
    }

    /// Where the apps are, in the order of the buttons.
    fn spots(&self) -> Vec<usize> {
        let taken = (0..self.cells.len()).filter(|cell| self.cells[*cell].is_some());
        taken.chain(DOCK..DOCK + self.dock.len()).collect()
    }

    fn take(&mut self, spot: usize) -> Option<App> {
        match spot.checked_sub(DOCK) {
            Some(at) => (at < self.dock.len()).then(|| self.dock.remove(at)),
            None => self.cells.get_mut(spot)?.take(),
        }
    }

    /// The others make room for it: up to the next cell that is free, or else up to the one before.
    fn put(&mut self, app: App, spot: usize, cells: usize) {
        if let Some(at) = spot.checked_sub(DOCK) {
            return self.dock.insert(at, app);
        }
        if self.cells.len() < cells {
            self.cells.resize(cells, None);
        }
        let is_free = |cell: &usize| self.cells[*cell].is_none();
        if let Some(free) = (spot..self.cells.len()).find(is_free) {
            self.cells[spot..=free].rotate_right(1);
        } else if let Some(free) = (0..spot).rev().find(is_free) {
            self.cells[free..=spot].rotate_left(1);
        } else {
            self.cells.insert(spot, None);
        }
        self.cells[spot] = Some(app);
    }

    fn save(&self, launcher: &mut dyn Launcher) {
        let id = |app: &App| app.id.to_string();
        launcher.set_dock(&self.dock.iter().map(id).collect::<Vec<_>>());
        launcher
            .set_cells(&self.cells.iter().map(|cell| cell.as_ref().map(id).unwrap_or_default()).collect::<Vec<_>>());
    }
}

impl State {
    fn load(&mut self, launcher: &mut dyn Launcher) {
        *self = Self { places: Places::load(launcher), screen: self.screen, ..Self::default() };
    }

    fn items(&self, spot: usize) -> Vec<(Deed, &str)> {
        let Some(app) = self.places.app(spot) else { return Vec::new() };
        let actions = app.actions.iter().enumerate().map(|(at, name)| (Deed::Action(at), name.as_str()));
        let pin = if spot >= DOCK {
            Some((Deed::Unpin, "Unpin"))
        } else {
            (self.places.dock.len() < Dock::MOST).then_some((Deed::Pin, "Pin"))
        };
        actions.chain(pin).collect()
    }

    fn choose(&mut self, spot: usize, deed: Deed, launcher: &mut dyn Launcher) {
        if let Deed::Action(action) = deed {
            if let Some(app) = self.places.app(spot) {
                launcher.act(&app.id, action);
            }
            return;
        }
        let Some(app) = self.places.take(spot) else { return };
        if deed == Deed::Pin {
            self.places.dock.push(app)
        } else {
            self.places.add(app)
        }
        self.places.save(launcher);
    }

    /// Where an app goes that is let go of here.
    fn spot(&self, others: &Places, (x, y): (i16, i16), screen: Rect) -> usize {
        let count = others.dock.len() + 1;
        if count <= Dock::MOST && y >= Dock::plate(1, screen).y {
            return DOCK + Dock::nearest(x, count, screen);
        }
        AppIcon::nearest((x, y), screen)
    }
}

impl Desktop {
    pub fn new(launcher: &mut dyn Launcher) -> Self {
        let mut state = State::default();
        state.load(launcher);
        Self { state: Mutex::new(state) }
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The finger is here since a long touch, and has not left the screen. Returns whether the screen must be drawn
    /// again: paper is slow, so an app does not follow every movement, but goes from place to place.
    pub fn drag(&self, to: (i16, i16)) -> bool {
        let mut state = self.state();
        let Some(screen) = state.screen else { return false };
        if let Some(spot) = state.held.take() {
            let mut others = state.places.clone();
            let Some(app) = others.take(spot) else { return false };
            state.menu = None;
            state.cursor = None;
            state.lifted = Some(Lifted { app, others, spot });
        }
        let Some(Lifted { app, others, spot }) = &state.lifted else { return false };
        let next = state.spot(others, to, screen);
        let (is_same, mut places) = (next == *spot, others.clone());
        if !is_same {
            places.put(app.clone(), next, AppIcon::rows(screen) * AppIcon::COLUMNS);
            state.places = places;
            if let Some(lifted) = &mut state.lifted {
                lifted.spot = next;
            }
        }
        !is_same
    }

    /// The finger has left the screen after a long touch. Returns whether the screen must be drawn again.
    pub fn let_go(&self, launcher: &mut dyn Launcher) -> bool {
        let mut state = self.state();
        state.held = None;
        if state.lifted.take().is_none() {
            return false;
        }
        state.places.save(launcher);
        state.load(launcher);
        true
    }

    /// Returns whether the screen must be drawn again.
    pub fn input(&self, input: Input, launcher: &mut dyn Launcher) -> bool {
        let mut state = self.state();
        if let Some(spot) = state.menu {
            let item = match input {
                Input::Tap(value @ ITEM..) => state.items(spot).get(value - ITEM).map(|(item, _)| *item),
                Input::Tap(CLOSE) | Input::Back => None,
                // What the menu is about may be gone.
                Input::Changed => None,
                _ => return false,
            };
            state.menu = None;
            if let Some(item) = item {
                state.choose(spot, item, launcher);
            }
            if item.is_some() || input == Input::Changed {
                state.load(launcher);
            }
            return true;
        }
        let spots = state.places.spots();
        let at = state.cursor.and_then(|cursor| spots.iter().position(|spot| *spot == cursor));
        let chosen = match input {
            Input::Tap(value) => Some(value),
            Input::Hold(value) => {
                state.held = state.places.app(value).is_some().then_some(value);
                state.menu = state.held.filter(|spot| !state.items(*spot).is_empty());
                return state.menu.is_some();
            }
            Input::Confirm => state.cursor,
            Input::Next => {
                state.cursor = spots.get(at.map_or(0, |at| (at + 1) % spots.len())).copied();
                return true;
            }
            Input::Previous => {
                state.cursor = at.and_then(|at| at.checked_sub(1)).map_or(spots.last(), |at| spots.get(at)).copied();
                return true;
            }
            Input::Changed => {
                state.load(launcher);
                return true;
            }
            Input::Turn { .. } | Input::Back | Input::Action(_) | Input::Menu(_) | Input::Typed => None,
        };
        if let Some(app) = chosen.and_then(|spot| state.places.app(spot)) {
            launcher.open_app(&app.id);
        }
        false
    }

    pub fn draw(&self, canvas: &mut dyn Canvas, screen: Rect) {
        let mut state = self.state();
        state.screen = Some(screen);
        canvas.pattern(screen);
        let Places { cells, dock } = &state.places;
        let lifted = state.lifted.as_ref().map(|lifted| lifted.spot);
        let marked = state.menu.or(lifted).or(state.cursor);
        // Under a menu there is nothing to touch.
        let is_free = state.menu.is_none() && lifted.is_none();
        for (cell, app) in cells.iter().enumerate() {
            if let Some(app) = app {
                AppIcon { app, value: is_free.then_some(cell), focus: marked == Some(cell) }
                    .draw(canvas, AppIcon::place(cell, screen));
            }
        }
        let in_dock = |spot: usize| spot.checked_sub(DOCK);
        if !dock.is_empty() {
            Dock { apps: dock, value: is_free.then_some(DOCK), focus: marked.and_then(in_dock) }.draw(canvas, screen);
        }
        if let Some(spot) = state.menu {
            // The menu stands beside the whole dock.
            let plate = |at| {
                let Rect { y, height, .. } = Dock::plate(dock.len(), screen);
                Rect { y, height, ..Dock::tile(at, dock.len(), screen) }
            };
            let place = in_dock(spot).map_or_else(|| AppIcon::place(spot, screen), plate);
            let items = state.items(spot);
            let items: Vec<Item> = items.iter().map(|(_, name)| Item::new((*name).to_owned())).collect();
            Menu { items: &items, value: ITEM, close: CLOSE }.draw(canvas, screen, place);
        }
    }
}
