//! How Picco and a phone find each other, and the screen that shows it.

use paperside_ui::app::Package;

pub mod networks;
pub mod screen;

pub const PACKAGE: Package = Package { about: include_str!("../app.json"), icon: include_str!("../icon.txt") };
