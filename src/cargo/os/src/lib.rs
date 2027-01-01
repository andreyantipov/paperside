//! What Paperside adds to the firmware: the home screen, the reader, the codes for a phone, the choice of a
//! network and, through its own crate, the web server.
//!
//! The screens only know the traits here, so they run and are tested on a computer. `device`
//! connects them to CrossPoint through the C++ in `bridge`.

pub mod canvas;
#[cfg(target_os = "espidf")]
mod device;
pub mod home;
pub mod phone;
pub mod reader;
pub mod sync;
pub mod tokens;
pub mod ui;
