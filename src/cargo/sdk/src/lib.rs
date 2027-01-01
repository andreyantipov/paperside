//! For apps that are released apart from Picco. An app implements `Program`, is made of `ui`, and ends with
//! `paperside_sdk::app!(MyApp)`. It is built for `wasm32-unknown-unknown` and runs in `src/cargo/runtime`.

pub use paperside_ui as ui;

use ui::app::Input;
use ui::canvas::{Canvas, Rect};

#[cfg(target_arch = "wasm32")]
pub mod device;

/// What the system does for an app. An app sees the files of its own folder and nothing else.
pub trait System {
    fn files(&mut self) -> Vec<String>;
    fn read(&mut self, name: &str) -> Option<Vec<u8>>;
    /// `false` if the file cannot be kept.
    fn write(&mut self, name: &str, bytes: &[u8]) -> bool;
    /// Leads back to the desktop.
    fn close(&mut self);
}

pub trait Program: Sized {
    fn new(system: &mut dyn System) -> Self;
    /// Returns whether the screen must be drawn again.
    fn input(&mut self, input: Input, system: &mut dyn System) -> bool;
    fn draw(&self, canvas: &mut dyn Canvas, screen: Rect);
}

/// Makes the program that Picco starts.
#[macro_export]
macro_rules! app {
    ($program:ty) => {
        #[cfg(target_arch = "wasm32")]
        mod exported {
            use super::*;
            use std::cell::RefCell;
            use $crate::device::Device;

            thread_local!(static PROGRAM: RefCell<Option<$program>> = const { RefCell::new(None) });

            #[unsafe(no_mangle)]
            extern "C" fn start() {
                PROGRAM.set(Some(<$program as $crate::Program>::new(&mut Device)));
            }
            #[unsafe(no_mangle)]
            extern "C" fn input(kind: i32, value: i32) -> i32 {
                let Some(input) = $crate::ui::app::Input::from_wire(kind, value) else { return 0 };
                PROGRAM.with_borrow_mut(|program| {
                    program.as_mut().is_some_and(|program| $crate::Program::input(program, input, &mut Device)) as i32
                })
            }
            #[unsafe(no_mangle)]
            extern "C" fn draw(x: i32, y: i32, width: i32, height: i32) {
                let screen = $crate::ui::canvas::Rect::new(x as i16, y as i16, width as i16, height as i16);
                PROGRAM.with_borrow(|program| {
                    if let Some(program) = program {
                        $crate::Program::draw(program, &mut Device, screen);
                    }
                });
            }
        }
    };
}
