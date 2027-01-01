//! How Picco and a phone find each other, and the screen that shows it.

use paperside_ui::app::App;
use paperside_ui::canvas::Icon;

pub mod networks;
pub mod screen;

pub const APP: App = App { name: "Sync", icon: Icon::Sync };
