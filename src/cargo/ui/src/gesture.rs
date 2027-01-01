//! What a movement of the finger means, for every screen. A screen only says what it is, so nobody has to learn it
//! twice, and a new app has all of it from the beginning.
//!
//! | The finger goes                    | What happens                                                                 |
//! | ---------------------------------- | ---------------------------------------------------------------------------- |
//! | up from the bottom edge            | the dock comes; if the finger goes on to the middle, or does it again, home   |
//! | down from the top edge             | the controls come                                                            |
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
    Dock = 3,
    /// They came from the top.
    Controls = 4,
}

impl Place {
    pub const ALL: [Self; 5] = [Self::Desktop, Self::App, Self::Sheet, Self::Dock, Self::Controls];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Meaning {
    Nothing = 0,
    Home = 1,
    Dock = 2,
    Controls = 3,
    Back = 4,
    Close = 5,
    Next = 6,
    Previous = 7,
}

/// How close to an edge a finger starts there, in percent. The side is narrow: next to it a book turns its pages.
const EDGE: i32 = 14;
const SIDE: i32 = 8;

/// Where the finger came down, where it left, and the size of the screen.
pub fn meaning(place: Place, from: (i32, i32), to: (i32, i32), (width, height): (i32, i32)) -> Meaning {
    let (right, down) = (to.0 - from.0, to.1 - from.1);
    if right.abs() > down.abs() {
        let is_back = place != Place::Desktop && from.0 <= width * SIDE / 100;
        return match right {
            ..0 => Meaning::Next,
            _ if is_back => Meaning::Back,
            _ => Meaning::Previous,
        };
    }
    let edge = height * EDGE / 100;
    let from_bottom = down < 0 && from.1 >= height - edge;
    let from_top = down > 0 && from.1 <= edge;
    match place {
        Place::Controls if down < 0 => Meaning::Close,
        Place::Controls => Meaning::Nothing,
        _ if from_top => Meaning::Controls,
        Place::Desktop => Meaning::Nothing,
        Place::Dock if from_bottom => Meaning::Home,
        _ if from_bottom && to.1 <= height / 2 => Meaning::Home,
        _ if from_bottom => Meaning::Dock,
        Place::Sheet | Place::Dock if down > 0 => Meaning::Close,
        _ => Meaning::Nothing,
    }
}
