//! The library, and the reader of a book. What they need from the device is behind traits.

use paperside_ui::app::Package;

pub mod library;
pub mod reader;

pub const PACKAGE: Package = Package { about: include_str!("../app.json"), icon: include_str!("../icon.txt") };
