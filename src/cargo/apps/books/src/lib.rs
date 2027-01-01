//! The library, and the reader of a book. What they need from the device is behind traits.

use paperside_ui::app::App;
use paperside_ui::canvas::Icon;

pub mod library;
pub mod reader;

pub const APP: App = App::built_in("books", "Books", Icon::Books);
