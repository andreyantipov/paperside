//! Pages that change by themselves while they are open, as what they show comes through the radio. Nothing else uses it
//! meanwhile.

use paperside_ui::app::Input;
use paperside_ui::navigation::window::Content;

/// The action in the window. Lower numbers are those of the lines.
pub const ACTION: usize = 0x7000;

/// Both return whether the screen must be drawn again.
pub trait Live: Content {
    fn input(&mut self, input: Input) -> bool;
    /// Called a few times in a second.
    fn poll(&mut self) -> bool;
}
