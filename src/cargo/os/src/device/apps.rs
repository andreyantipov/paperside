use paperside_ui::app::App;
use paperside_ui::canvas::Icon;

/// The apps that come with Picco, in the order of `App` in `bridge/home/DockActivity.cpp`. The settings are those of
/// CrossPoint.
pub const APPS: [App; 3] = [books_app::APP, sync_app::APP, App { name: "Settings", icon: Icon::Settings }];
