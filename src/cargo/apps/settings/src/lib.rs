//! What can be set on Picco itself. What is turned on and off more often is in the controls.

use paperside_ui::app::Package;

pub mod choices;
pub mod screen;

pub const PACKAGE: Package = Package { about: include_str!("../app.json"), icon: include_str!("../icon.txt") };
