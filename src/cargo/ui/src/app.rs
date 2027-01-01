//! What the system and an app know of each other. An app says what it is, and gets what the finger and the buttons did.
//! The gestures, the dock and the line with the clock are not its business, and neither are other apps.

use std::borrow::Cow;

use crate::canvas::{Icon, Image};
use crate::date::Date;

/// How an app shows itself on the desktop and in the dock.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct App {
    /// What the system calls it, which never changes.
    pub id: Cow<'static, str>,
    pub name: Cow<'static, str>,
    pub icon: Image,
    /// What it can do from its menu on the desktop, in one word each.
    pub actions: Vec<String>,
    pub badge: Badge,
    /// Today, if its icon shows that, as the one of a calendar does.
    pub today: Option<Date>,
}

/// What an icon says about its app.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Badge {
    #[default]
    None,
    /// Something is new.
    Dot,
    /// So many things are new.
    Count(u16),
    /// It is turned off.
    Off,
}

impl App {
    /// One that comes with Picco.
    pub const fn built_in(id: &'static str, name: &'static str, icon: Icon) -> Self {
        Self {
            id: Cow::Borrowed(id),
            name: Cow::Borrowed(name),
            icon: Image::Icon(icon),
            actions: Vec::new(),
            badge: Badge::None,
            today: None,
        }
    }
}

/// Of a touch on the step back. It comes as `Input::Back`, so no app has to know of it. The screen counts in 16 bits.
pub const BACK: usize = 0x7FFF;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Input {
    /// What was touched, as the app has named it while it was drawn.
    Tap(usize),
    /// A long touch of something that can be held.
    Hold(usize),
    /// A swipe to another page.
    Turn {
        forward: bool,
    },
    Next,
    Previous,
    Confirm,
    Back,
    /// It was opened with one of its actions.
    Action(usize),
    /// A phone has changed its files.
    Changed,
    /// What it has asked for was written, and the system has it.
    Typed,
}
