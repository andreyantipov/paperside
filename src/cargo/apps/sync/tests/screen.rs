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
    screen.draw(&mut page, SCREEN);
    assert_eq!(page.problems(), [""; 0], "{:?}", page.texts);
    page
}

/// Touches the button with this title.
fn touch(screen: &Screen, title: &str, device: &mut Fake) -> bool {
    let page = draw(screen);
    let at = page.texts.iter().position(|text| text == title).expect("it is there");
    screen.touch(page.touch[at].1, device)
}

#[test]
fn it_goes_from_off_to_the_codes_to_a_phone() {
    let mut device = Fake { link: Link::Off, closed: false };
    let screen = Screen::new(&mut device);
    assert!(draw(&screen).texts.contains(&"Sync is off".into()));
    assert!(touch(&screen, "Turn On", &mut device));
    assert!(draw(&screen).codes.is_empty());

    device.link = Link::Ready(Network { name: "Paperside; 1".into(), password: "secret".into() });
    assert!(screen.update(&mut device));
    assert!(!screen.update(&mut device));
    assert_eq!(draw(&screen).codes, [r"WIFI:T:WPA;S:Paperside\; 1;P:secret;;", "http://paperside.local"]);

    device.link = Link::Connected;
    assert!(screen.update(&mut device));
    assert!(draw(&screen).texts.contains(&"Connected".into()));
    assert!(touch(&screen, "Turn Off", &mut device));
    assert!(draw(&screen).texts.contains(&"Sync is off".into()));
    assert!(!touch(&screen, "Done", &mut device));
    assert!(device.closed);
}

#[test]
fn a_long_name_of_a_network_fits() {
    let long = "The longest name that one may have".to_owned();
    let link = Link::Ready(Network { name: long.clone(), password: long });
    draw(&Screen::new(&mut Fake { link, closed: false }));
}
