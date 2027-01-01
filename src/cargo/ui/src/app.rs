//! What the system and an app know of each other. An app says what it is, and gets what the finger and the buttons did.
//! The gestures, the dock and the line with the clock are not its business, and neither are other apps.

use crate::canvas::Icon;

/// How an app shows itself on the desktop and in the dock.
#[derive(Clone, Copy, Debug)]
pub struct App {
    pub name: &'static str,
    pub icon: Icon,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Input {
    /// What was touched, as the app has named it while it was drawn.
    Tap(usize),
    /// A swipe to another page.
    Turn {
        forward: bool,
    },
    Next,
    Previous,
    Confirm,
    Back,
}
