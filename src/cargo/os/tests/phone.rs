mod support;

use paperside_os::phone::{Network, Phone};
use support::{Page, SCREEN};

fn draw(phone: &Phone) -> Page {
    let mut page = Page::default();
    phone.draw(&mut page, SCREEN);
    assert_eq!(page.problems(), [""; 0], "{:?}", page.texts);
    page
}

#[test]
fn both_codes_are_there_as_soon_as_the_network_is() {
    let phone = Phone::new(None);
    assert!(draw(&phone).codes.is_empty());

    let network = Some(Network { name: "Paperside; 1".into(), password: "secret".into() });
    assert!(phone.update(network.clone()));
    assert!(!phone.update(network));
    assert_eq!(draw(&phone).codes, [r"WIFI:T:WPA;S:Paperside\; 1;P:secret;;", "http://paperside.local"]);
}

#[test]
fn a_long_name_of_a_network_fits() {
    let long = "The longest name that one may have".to_owned();
    draw(&Phone::new(Some(Network { name: long.clone(), password: long })));
}
