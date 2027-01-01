//! What every screen of Picco is made of: the components, in the folders and under the names of `src/packages/libs/ui`,
//! and the `Canvas` that they draw on. Nothing here knows the firmware, so screens run and are tested on a computer.

pub mod app;
pub mod canvas;
pub mod date;
pub mod gesture;
#[cfg(feature = "testing")]
pub mod testing;
pub mod tokens;
pub mod wire;

pub mod input {
    pub mod button;
    pub mod check;
    pub mod choice;
    pub mod slider;
    pub mod stepper;
    pub mod switch;
    pub mod toggle;
}
pub mod collection {
    pub mod options;
    pub mod rows;
}
pub mod layout {
    pub mod book_row;
    pub mod cover;
    pub mod entry;
    pub mod flow;
    pub mod line;
    pub mod list;
    pub mod notice;
}
pub mod navigation {
    pub mod app_icon;
    mod badge;
    pub mod dock;
    pub mod page;
    pub mod window;
}
pub mod presentation {
    pub mod alert;
    pub mod menu;
    pub mod sheet;
}
pub mod status {
    pub mod message;
    pub mod progress;
}

const LINE: u8 = 1;
/// Around what the buttons are on.
const FOCUS: u8 = 3;
