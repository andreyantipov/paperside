//! The components of Picco's screens, in the folders and under the names of `src/packages/libs/ui`.

pub mod input {
    pub mod button;
    pub mod stepper;
    pub mod switch;
}
pub mod layout {
    pub mod cover;
    pub mod list;
    pub mod notice;
}
pub mod navigation {
    pub mod page;
    pub mod tab_bar;
}
pub mod presentation {
    pub mod sheet;
}
pub mod status {
    pub mod progress;
}

const LINE: u8 = 1;
/// Around what the buttons are on.
const FOCUS: u8 = 3;
