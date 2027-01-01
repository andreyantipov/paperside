//! What a movement of the finger means, for every screen. A screen only says what it is, so nobody has to learn it
//! twice, and a new app has all of it from the beginning.
//!
//! | The finger goes                    | What happens                                                                 |
//! | ---------------------------------- | ---------------------------------------------------------------------------- |
//! | up from the bottom edge            | the desktop                                                                  |
//! | down from the top edge             | the controls come, and from the mark its menu                                |
//! | down elsewhere on the desktop      | the controls as well: nothing else is there to be moved                      |
//! | to the right from the left edge    | back                                                                         |
//! | to the left, or right elsewhere    | the next page, the one before                                                |
//! | the way that something came from   | it goes away again; a touch beside it does the same                          |

/// What is on the screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Place {
    /// It has the dock, and nothing behind it.
    Desktop = 0,
    App = 1,
    /// Something of an app that came from the bottom.
    Sheet = 2,
    /// They came from the top, and so does the menu of the mark.
    Controls = 3,
}

impl Place {
    pub const ALL: [Self; 4] = [Self::Desktop, Self::App, Self::Sheet, Self::Controls];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Meaning {
    Nothing = 0,
    Home = 1,
    Controls = 2,
    Back = 3,
    Close = 4,
    Next = 5,
    Previous = 6,
    /// The menu of the mark.
    System = 7,
}

/// How close to an edge a finger starts there. It is as far when the screen is turned: a finger does not get smaller.
/// The side is narrow: next to it a book turns its pages.
const EDGE: i32 = 112;
const SIDE: i32 = 38;

/// Where the finger came down, where it left, and the height of the screen. The mark reaches this far from the left, and
/// is not there with 0.
pub fn meaning(place: Place, from: (i32, i32), to: (i32, i32), height: i32, mark: i32) -> Meaning {
    let (right, down) = (to.0 - from.0, to.1 - from.1);
    if right.abs() > down.abs() {
        let is_back = place != Place::Desktop && from.0 <= SIDE;
        return match right {
            ..0 => Meaning::Next,
            _ if is_back => Meaning::Back,
            _ => Meaning::Previous,
        };
    }
    let from_bottom = down < 0 && from.1 >= height - EDGE;
    let from_top = down > 0 && from.1 <= EDGE;
    match place {
        Place::Controls if down < 0 => Meaning::Close,
        Place::Controls => Meaning::Nothing,
        _ if from_top && from.0 < mark => Meaning::System,
        _ if from_top => Meaning::Controls,
        Place::Desktop if down > 0 => Meaning::Controls,
        Place::Desktop => Meaning::Nothing,
        _ if from_bottom => Meaning::Home,
        Place::Sheet if down > 0 => Meaning::Close,
        _ => Meaning::Nothing,
    }
}
