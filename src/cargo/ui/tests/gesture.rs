use paperside_ui::gesture::{Meaning, Place, meaning};

const SCREEN: (i32, i32) = (480, 800);

/// What it means on the desktop, in an app, on a sheet, on the dock and on the controls.
fn all(from: (i32, i32), to: (i32, i32)) -> [Meaning; 5] {
    Place::ALL.map(|place| meaning(place, from, to, SCREEN))
}

#[test]
fn the_edges_mean_the_same_everywhere() {
    use Meaning::{Close, Controls, Dock, Home, Nothing};
    assert_eq!(all((240, 797), (240, 600)), [Nothing, Dock, Dock, Home, Close], "a short way up");
    assert_eq!(all((240, 797), (240, 300)), [Nothing, Home, Home, Home, Close], "a long way up");
    assert_eq!(all((240, 4), (240, 400)), [Controls, Controls, Controls, Controls, Nothing], "down from the top");
}

#[test]
fn what_came_goes_the_way_it_came() {
    use Meaning::{Close, Nothing};
    assert_eq!(all((240, 400), (250, 600)), [Nothing, Nothing, Close, Close, Nothing], "down");
    assert_eq!(all((240, 600), (250, 400)), [Nothing, Nothing, Nothing, Nothing, Close], "up");
}

#[test]
fn pages_turn_and_the_left_edge_leads_back() {
    use Meaning::{Back, Next, Previous};
    assert_eq!(all((400, 400), (80, 420)), [Next; 5], "to the left");
    assert_eq!(all((200, 400), (400, 420)), [Previous; 5], "to the right");
    assert_eq!(all((60, 400), (300, 420)), [Previous; 5], "to the right, next to the edge");
    assert_eq!(all((5, 400), (300, 420)), [Previous, Back, Back, Back, Back], "to the right from the edge");
}

#[test]
fn a_screen_on_its_side_has_the_same_edges() {
    let way = |to| meaning(Place::App, (400, 475), (400, to), (800, 480));
    assert_eq!([way(300), way(200)], [Meaning::Dock, Meaning::Home]);
}
