//! What Picco starts with, and where every way out of an app leads: the apps by their names.

use std::sync::{Mutex, PoisonError};

use paperside_ui::app::{App, Input};
use paperside_ui::canvas::{Canvas, Rect};
use paperside_ui::layout::line::Line;
use paperside_ui::navigation::{app_icon::AppIcon, page::page};
use paperside_ui::tokens::spacing;

use crate::dock::Launcher;

const COLUMNS: usize = 4;

/// Input and drawing come from different tasks.
pub struct Desktop {
    apps: &'static [App],
    /// The app that the buttons are on. Touch needs no cursor, so there is none before a button is pressed.
    cursor: Mutex<Option<usize>>,
}

impl Desktop {
    pub const fn new(apps: &'static [App]) -> Self {
        Self { apps, cursor: Mutex::new(None) }
    }

    /// Returns whether the screen must be drawn again.
    pub fn input(&self, input: Input, launcher: &mut dyn Launcher) -> bool {
        let mut cursor = self.cursor.lock().unwrap_or_else(PoisonError::into_inner);
        let chosen = match input {
            Input::Tap(value) => Some(value),
            Input::Confirm => *cursor,
            Input::Next => {
                *cursor = Some(cursor.map_or(0, |at| (at + 1) % self.apps.len()));
                return true;
            }
            Input::Previous => {
                *cursor = Some(cursor.unwrap_or(0).checked_sub(1).unwrap_or(self.apps.len() - 1));
                return true;
            }
            Input::Turn { .. } | Input::Back => None,
        };
        if let Some(app) = chosen {
            launcher.open_app(app);
        }
        false
    }

    pub fn draw(&self, canvas: &mut dyn Canvas, screen: Rect) {
        let cursor = *self.cursor.lock().unwrap_or_else(PoisonError::into_inner);
        canvas.pattern(screen);
        Line.draw(canvas, screen);
        let area = page(screen);
        // The first and the last tile of a row stand at the margins, as everything on every other screen.
        let gap = (area.width - COLUMNS as i16 * AppIcon::TILE) / (COLUMNS as i16 - 1);
        for (row, apps) in self.apps.chunks(COLUMNS).enumerate() {
            let y = area.y + row as i16 * (AppIcon::HEIGHT + spacing::L);
            let places = Rect { y, height: AppIcon::HEIGHT, ..area }.columns(COLUMNS as i16, gap);
            for (column, (app, place)) in apps.iter().zip(places).enumerate() {
                let value = row * COLUMNS + column;
                let focus = cursor == Some(value);
                AppIcon { app: *app, value, focus }.draw(canvas, place);
            }
        }
    }
}
