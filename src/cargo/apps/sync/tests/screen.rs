use paperside_ui::app::Input;
use paperside_ui::navigation::window::show;
use paperside_ui::testing::{Page, SCREEN};
use sync_app::screen::{Device, Link, Network, Screen};

struct Fake {
    link: Link,
    closed: bool,
}

impl Device for Fake {
    fn link(&mut self) -> Link {
        self.link.clone()
    }
    fn turn(&mut self, on: bool) {
        self.link = if on { Link::Starting } else { Link::Off };
    }
    fn close(&mut self) {
        self.closed = true;
    }
}

fn draw(screen: &Screen) -> Page {
    let mut page = Page::default();
    show(screen, &mut page, SCREEN);
    assert_eq!(page.problems(), [""; 0], "{:?}", page.texts);
    page
}

/// The codes that are shown.
fn codes(screen: &Screen) -> Vec<String> {
    draw(screen).codes
}

/// Touches the switch, which is all there is to touch beside the step back.
fn turn(screen: &Screen, device: &mut Fake) -> bool {
    let touch = draw(screen).touch;
    assert_eq!(touch.len(), 2);
    screen.input(Input::Tap(touch[0].1), device)
}

fn network() -> Network {
    Network { name: "Paperside; 1".into(), password: "secret".into() }
}

const JOIN: &str = r"WIFI:T:WPA;S:Paperside\; 1;P:secret;;";
const OPEN: &str = "http://paperside.local";

#[test]
fn each_step_is_over_once_the_phone_has_done_it() {
    let mut device = Fake { link: Link::Off, closed: false };
    let screen = Screen::new(&mut device);
    assert!(draw(&screen).texts.contains(&"Sync is off".into()));
    assert!(turn(&screen, &mut device));
    assert!(codes(&screen).is_empty());

    device.link = Link::Alone(network());
    assert!(screen.update(&mut device));
    assert!(!screen.update(&mut device));
    assert_eq!(codes(&screen), [JOIN]);
    device.link = Link::Joined(network());
    assert!(screen.update(&mut device));
    assert_eq!(codes(&screen), [OPEN]);
    device.link = Link::Connected;
    assert!(screen.update(&mut device));
    assert!(codes(&screen).is_empty());
    assert!(draw(&screen).texts.contains(&"Connected".into()));

    assert!(turn(&screen, &mut device));
    assert!(draw(&screen).texts.contains(&"Sync is off".into()));
    assert!(!screen.input(Input::Back, &mut device));
    assert!(device.closed);
}

#[test]
fn a_swipe_shows_the_other_step() {
    let mut device = Fake { link: Link::Joined(network()), closed: false };
    let screen = Screen::new(&mut device);
    let mut swipe = |forward| screen.input(Input::Turn { forward }, &mut device);
    assert!(!swipe(true));
    assert!(swipe(false));
    assert_eq!(codes(&screen), [JOIN], "for another phone");
    assert!(!swipe(false));
    assert!(swipe(true));
    assert_eq!(codes(&screen), [OPEN]);
}

#[test]
fn a_long_name_of_a_network_fits() {
    let long = "The longest name that one may have".to_owned();
    let link = Link::Alone(Network { name: long.clone(), password: long });
    draw(&Screen::new(&mut Fake { link, closed: false }));
}
