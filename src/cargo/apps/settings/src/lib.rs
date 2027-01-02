//! What can be set on Picco itself. What is turned on and off more often is in the controls.

use paperside_ui::app::Package;

pub mod choices;
pub mod lines;
pub mod live;
pub mod remote;
pub mod screen;
pub mod update;
pub mod wifi;

pub const PACKAGE: Package = Package { about: include_str!("../app.json"), icon: include_str!("../icon.txt") };
