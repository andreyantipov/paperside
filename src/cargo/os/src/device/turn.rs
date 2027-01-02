//! How the text of a book is turned. CrossPoint keeps the side, and a small file the wish that Picco finds it out.

use std::sync::{Mutex, PoisonError};

use launcher::turn::{Known, Pull, TO_THE_LEFT, Turn, Turning, UPRIGHT};

use super::files;

/// It is there while Picco turns the text by itself, with what it knows of the sensor.
const AUTO: &str = "/.paperside/turn";
/// What is in it until then.
const NOTHING_YET: &str = "auto";

unsafe extern "C" {
    fn ps_side() -> u8;
    fn ps_set_side(side: u8);
    fn ps_can_feel() -> bool;
    /// Writes three numbers. Returns `false` if the sensor sleeps.
    fn ps_feel(pull: *mut f32) -> bool;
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

fn feel() -> Option<Pull> {
    let mut pull = Pull::default();
    unsafe { ps_feel(pull.as_mut_ptr()) }.then_some(pull)
}

fn kept() -> Option<Known> {
    Known::from_text(&String::from_utf8_lossy(&files::read(AUTO)?))
}

pub fn set(turn: Turn) {
    if turn == Turn::Auto {
        // Whoever touches it reads what is written there, so this very moment tells which way up is. A moment later
        // Picco may be turned already, to see whether it works. On a table, what was learned before still holds.
        let known = feel().and_then(|pull| Known::learn(pull, unsafe { ps_side() })).or_else(kept);
        files::write(AUTO, known.map_or_else(|| NOTHING_YET.into(), Known::to_text).as_bytes());
        return keep(Some(Turning::new(known)));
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

/// A book was opened.
#[unsafe(no_mangle)]
pub extern "C" fn ps_turn_begin() {
    keep((now() == Turn::Auto).then(|| Turning::new(kept())));
}

/// Whether the sensor is needed. It can be chosen while a book is open.
#[unsafe(no_mangle)]
pub extern "C" fn ps_turns_itself() -> bool {
    TURNING.lock().unwrap_or_else(PoisonError::into_inner).is_some()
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
