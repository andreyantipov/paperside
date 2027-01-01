//! How the text of a book is turned. CrossPoint keeps the side, and a small file the wish that Picco finds it out.

use std::sync::{Mutex, PoisonError};

use launcher::turn::{Known, TO_THE_LEFT, Turn, Turning, UPRIGHT};

use super::files;

/// It is there while Picco turns the text by itself, with what it knows of the sensor.
const AUTO: &str = "/.paperside/turn";
/// What is in it until then.
const NOTHING_YET: &str = "auto";

unsafe extern "C" {
    fn ps_side() -> u8;
    fn ps_set_side(side: u8);
    fn ps_can_feel() -> bool;
}

static TURNING: Mutex<Option<Turning>> = Mutex::new(None);

fn keep(turning: Option<Turning>) {
    *TURNING.lock().unwrap_or_else(PoisonError::into_inner) = turning;
}

pub fn can_feel() -> bool {
    unsafe { ps_can_feel() }
}

pub fn now() -> Turn {
    if can_feel() && files::read(AUTO).is_some() {
        return Turn::Auto;
    }
    if unsafe { ps_side() } % 2 == 0 { Turn::Portrait } else { Turn::Landscape }
}

pub fn set(turn: Turn) {
    if turn == Turn::Auto {
        // It learns anew, so whoever finds the text turned in a wrong way only chooses it again.
        files::write(AUTO, NOTHING_YET.as_bytes());
        return keep(Some(Turning::default()));
    }
    files::remove(AUTO);
    keep(None);
    let side = unsafe { ps_side() };
    match turn {
        Turn::Portrait => unsafe { ps_set_side(UPRIGHT) },
        Turn::Landscape if side % 2 == 0 => unsafe { ps_set_side(TO_THE_LEFT) },
        _ => {}
    }
}

/// A book was opened. Returns whether the sensor is needed for it.
#[unsafe(no_mangle)]
pub extern "C" fn ps_turn_begin() -> bool {
    let kept = files::read(AUTO).filter(|_| can_feel());
    let is_auto = kept.is_some();
    keep(kept.map(|text| Turning::new(Known::from_text(&String::from_utf8_lossy(&text)))));
    is_auto
}

/// What the sensor feels. Turns the text if Picco is held in another way by now.
#[unsafe(no_mangle)]
pub extern "C" fn ps_turn_feel(x: f32, y: f32, z: f32) {
    let mut kept = TURNING.lock().unwrap_or_else(PoisonError::into_inner);
    let Some(turning) = kept.as_mut() else { return };
    let knew = turning.known;
    let side = turning.feel([x, y, z], unsafe { ps_side() });
    if let Some(known) = turning.known.filter(|_| knew.is_none()) {
        files::write(AUTO, known.to_text().as_bytes());
    }
    if let Some(side) = side {
        unsafe { ps_set_side(side) };
    }
}

/// The phone has chosen a side.
#[unsafe(no_mangle)]
pub extern "C" fn ps_turn_end() {
    files::remove(AUTO);
    keep(None);
}
