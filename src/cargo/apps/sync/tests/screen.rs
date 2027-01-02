use paperside_ui::app::Input;
use paperside_ui::navigation::window::show;
use paperside_ui::testing::{Page, SCREEN};
use sync_app::screen::{Device, Invitation, Link, Screen};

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

/// Touches the line or the button with these words.
fn touch(screen: &Screen, words: &str, device: &mut Fake) -> bool {
    let value = draw(screen).touched(words).unwrap();
    screen.input(Input::Tap(value), device)
}

const SWITCH: &str = "Sync with a Phone";
const ADDRESS: &str = "https://paperside.app/#DGoZsJyjcXFiVYUPQ0yFRaR0t5mDMQ0YkDsM5oTZz5cq1w2e3r4t5y";
const WIFI: &str = r"WIFI:T:WPA;S:Paperside\; 1;P:secret;;";

fn invitation() -> Invitation {
    Invitation { address: ADDRESS.into(), network: "Paperside; 1".into(), password: "secret".into() }
}

#[test]
fn shows_what_there_is_to_do_until_the_phone_is_there() {
    let mut device = Fake { link: Link::Off, closed: false };
    let screen = Screen::new(&mut device);
    assert!(draw(&screen).texts.contains(&"Sync is off".into()));
    assert!(touch(&screen, SWITCH, &mut device));
    assert!(codes(&screen).is_empty());

    device.link = Link::Alone(invitation());
    assert!(screen.update(&mut device));
    assert!(!screen.update(&mut device));
    assert_eq!(codes(&screen), [ADDRESS]);
    assert!(touch(&screen, "Next", &mut device));
    assert_eq!(codes(&screen), [WIFI]);
    device.link = Link::Joined(invitation());
    assert!(screen.update(&mut device));
    assert!(draw(&screen).texts.contains(&"Open Paperside".into()));
    device.link = Link::Connected;
    assert!(screen.update(&mut device));
    assert!(codes(&screen).is_empty());
    assert!(draw(&screen).texts.contains(&"Connected".into()));

    assert!(touch(&screen, SWITCH, &mut device));
    assert!(draw(&screen).texts.contains(&"Sync is off".into()));
    assert!(!screen.input(Input::Back, &mut device));
    assert!(device.closed);
}

#[test]
fn a_swipe_shows_the_other_step() {
    let mut device = Fake { link: Link::Joined(invitation()), closed: false };
    let screen = Screen::new(&mut device);
    let mut swipe = |forward| screen.input(Input::Turn { forward }, &mut device);
    assert!(!swipe(false));
    assert!(swipe(true));
    assert_eq!(codes(&screen), [WIFI], "for another phone");
    assert!(!swipe(true));
    assert!(swipe(false));
    assert_eq!(codes(&screen), [ADDRESS]);
}
