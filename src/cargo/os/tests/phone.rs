mod support;

use paperside_os::phone::{Phone, Step};
use support::{Page, SCREEN};

fn draw(phone: &Phone) -> Page {
    let mut page = Page::default();
    phone.draw(&mut page, SCREEN);
    assert_eq!(page.problems(), [""; 0], "{:?}", page.texts);
    page
}

#[test]
fn the_second_code_follows_the_first() {
    let phone = Phone::new(Step::Start);
    for step in [Step::Start, Step::Bluetooth] {
        phone.update(step);
        assert!(draw(&phone).codes.is_empty());
    }

    let join = Step::Join { network: "Paperside; 1".into(), password: "secret".into() };
    assert!(phone.update(join.clone()));
    assert!(!phone.update(join));
    assert_eq!(draw(&phone).codes, [r"WIFI:T:WPA;S:Paperside\; 1;P:secret;;"]);

    assert!(phone.update(Step::Open { network: None }));
    assert_eq!(draw(&phone).codes, ["http://paperside.local"]);
}

#[test]
fn a_long_name_of_a_network_fits() {
    let network = "The longest name that one may have".to_owned();
    let page = draw(&Phone::new(Step::Open { network: Some(network.clone()) }));
    assert!(page.texts.contains(&format!("in {network}")));
    draw(&Phone::new(Step::Join { network: network.clone(), password: network }));
}
