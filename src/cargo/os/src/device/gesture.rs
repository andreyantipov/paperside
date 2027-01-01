use paperside_ui::gesture::{Meaning, Place, meaning};

/// From `sx, sy` to `ex, ey` on a screen of this height, with the mark as wide as this.
#[unsafe(no_mangle)]
pub extern "C" fn ps_meaning(place: u8, sx: i32, sy: i32, ex: i32, ey: i32, height: i32, mark: i32) -> u8 {
    let place = Place::ALL.get(usize::from(place));
    place.map_or(Meaning::Nothing, |place| meaning(*place, (sx, sy), (ex, ey), height, mark)) as u8
}
