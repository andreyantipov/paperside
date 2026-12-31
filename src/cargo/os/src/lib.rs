//! What Paperside adds to the firmware: the home screen, the one for the iPhone and, through its own crate, the web server.
//!
//! The screens only know the traits here, so they run and are tested on a computer. `device`
//! connects them to CrossPoint through the C++ in `bridge`.

pub mod canvas;
#[cfg(target_os = "espidf")]
mod device;
pub mod home;
pub mod phone;
pub mod tokens;
pub mod ui;
