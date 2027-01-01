use paperside_ui::gesture::{Meaning, Place, meaning};

const SCREEN: i32 = 800;

/// What it means on the desktop, in an app, on a sheet and on the controls.
fn all(from: (i32, i32), to: (i32, i32)) -> [Meaning; 4] {
    Place::ALL.map(|place| meaning(place, from, to, SCREEN, 110))
}

#[test]
fn the_edges_mean_the_same_everywhere() {
    use Meaning::{Close, Controls, Home, Nothing};
    assert_eq!(all((240, 797), (240, 600)), [Nothing, Home, Home, Close], "a short way up");
    assert_eq!(all((240, 797), (240, 300)), [Nothing, Home, Home, Close], "a long way up");
    assert_eq!(all((240, 4), (240, 400)), [Controls, Controls, Controls, Nothing], "down from the top");
}

#[test]
fn what_came_goes_the_way_it_came() {
    use Meaning::{Close, Controls, Nothing};
    assert_eq!(all((240, 400), (250, 600)), [Controls, Nothing, Close, Nothing], "down");
    assert_eq!(all((240, 600), (250, 400)), [Nothing, Nothing, Nothing, Close], "up");
}

#[test]
fn the_menu_of_the_mark_comes_from_the_mark() {
    use Meaning::{Controls, Nothing, System};
    assert_eq!(all((40, 10), (60, 300)), [System, System, System, Nothing]);
    assert_eq!(meaning(Place::App, (40, 10), (60, 300), SCREEN, 0), Controls, "a screen without the mark");
}

#[test]
fn pages_turn_and_the_left_edge_leads_back() {
    use Meaning::{Back, Next, Previous};
    assert_eq!(all((400, 400), (80, 420)), [Next; 4], "to the left");
    assert_eq!(all((200, 400), (400, 420)), [Previous; 4], "to the right");
    assert_eq!(all((60, 400), (300, 420)), [Previous; 4], "to the right, next to the edge");
    assert_eq!(all((5, 400), (300, 420)), [Previous, Back, Back, Back], "to the right from the edge");
}

#[test]
fn a_screen_on_its_side_has_the_same_edges() {
    let turned = |from, to| meaning(Place::App, from, to, 480, 0);
    assert_eq!(turned((400, 475), (400, 300)), Meaning::Home);
    // The long side has hardly a frame, so a finger starts further in.
    assert_eq!(turned((400, 380), (400, 200)), Meaning::Home);
    assert_eq!(turned((400, 100), (400, 300)), Meaning::Controls);
}
