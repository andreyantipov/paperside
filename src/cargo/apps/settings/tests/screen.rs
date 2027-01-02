use paperside_ui::app::Input;
use paperside_ui::canvas::Rect;
use paperside_ui::navigation::window::show;
use paperside_ui::testing::{Page, SCREEN};
use settings_app::choices::{Long, PAGES, Place, Setting};
use settings_app::screen::{Device, Screen};

#[derive(Default)]
struct Fake {
    set: Vec<(Setting, usize)>,
    without: Option<Setting>,
    /// It has no radio and no clock.
    is_plain: bool,
    opened: Vec<Place>,
    chosen: Vec<(Long, usize)>,
    closed: bool,
}

impl Device for Fake {
    fn value(&mut self, setting: Setting) -> Option<usize> {
        let set = self.set.iter().rev().find(|(other, _)| *other == setting);
        (self.without != Some(setting)).then(|| set.map_or(0, |(_, choice)| *choice))
    }
    fn set(&mut self, setting: Setting, choice: usize) {
        self.set.push((setting, choice));
    }
    fn list(&mut self, long: Long) -> Vec<String> {
        match long {
            Long::Zone if self.is_plain => Vec::new(),
            Long::Zone => (0..50).map(|at| format!("Singapore / Manila / Kuala Lumpur {at}")).collect(),
            Long::Font => vec!["Noto Sans".into(), "Literata".into()],
        }
    }
    fn chosen(&mut self, long: Long) -> usize {
        self.chosen.iter().rev().find(|(other, _)| *other == long).map_or(0, |(_, at)| *at)
    }
    fn choose(&mut self, long: Long, at: usize) {
        self.chosen.push((long, at));
    }
    fn has(&mut self, place: Place) -> bool {
        !self.is_plain || !matches!(place, Place::Remote)
    }
    fn open(&mut self, place: Place) {
        self.opened.push(place);
    }
    fn about(&mut self) -> Vec<(&'static str, String)> {
        vec![("Version", "1.2.3".into()), ("Battery", "100%".into())]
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

/// Touches these words, as a finger does.
fn touch(screen: &Screen, words: &str, device: &mut Fake) -> bool {
    let page = draw(screen);
    let value = page.touched(words).unwrap_or_else(|| panic!("{words} cannot be touched among {:?}", page.texts));
    screen.input(Input::Tap(value), device)
}

#[test]
fn every_page_fits_and_leads_back() {
    let mut device = Fake::default();
    let screen = Screen::new(&mut device);
    for (title, ..) in PAGES {
        if !touch(&screen, title, &mut device) {
            continue;
        }
        draw(&screen);
        assert!(screen.input(Input::Back, &mut device));
        assert!(draw(&screen).texts.contains(&title.into()));
    }
    assert_eq!(device.opened, [Place::Wifi, Place::Remote, Place::Update]);
    assert!(!screen.input(Input::Back, &mut device));
    assert!(device.closed);
}

#[test]
fn a_choice_is_kept_and_leads_back_to_its_page() {
    for setting in Setting::ALL.into_iter().filter(|setting| !setting.is_switch()) {
        let mut device = Fake::default();
        let screen = Screen::new(&mut device);
        let title = setting.title();
        let found = PAGES.iter().any(|(page, ..)| {
            let opened = touch(&screen, page, &mut device);
            opened && (draw(&screen).texts.contains(&title.into()) || !screen.input(Input::Back, &mut device))
        });
        assert!(found, "{title} is on no page");
        for (at, choice) in setting.choices().iter().enumerate().rev() {
            assert!(touch(&screen, title, &mut device));
            assert!(touch(&screen, choice, &mut device));
            assert_eq!(device.set.last(), Some(&(setting, at)));
            let texts = draw(&screen).texts;
            assert!(texts.contains(&title.into()) && texts.contains(&(*choice).into()), "{texts:?}");
        }
    }
}

#[test]
fn a_switch_turns_at_once() {
    let mut device = Fake::default();
    let screen = Screen::new(&mut device);
    touch(&screen, "Reading", &mut device);
    assert!(touch(&screen, "Hyphens", &mut device));
    assert!(touch(&screen, "Hyphens", &mut device));
    assert_eq!(device.set, [(Setting::Hyphens, 1), (Setting::Hyphens, 0)]);
}

#[test]
fn a_font_is_chosen_from_those_on_the_card() {
    let mut device = Fake::default();
    let screen = Screen::new(&mut device);
    touch(&screen, "Reading", &mut device);
    assert!(draw(&screen).texts.contains(&"Noto Sans".into()));
    assert!(touch(&screen, "Font", &mut device));
    assert!(touch(&screen, "Literata", &mut device));
    assert_eq!(device.chosen, [(Long::Font, 1)]);
    let texts = draw(&screen).texts;
    assert!(texts.contains(&"Reading".into()) && texts.contains(&"Literata".into()), "{texts:?}");
}

#[test]
fn a_long_list_opens_where_the_chosen_one_is() {
    let mut device = Fake { chosen: vec![(Long::Zone, 20)], ..Fake::default() };
    let screen = Screen::new(&mut device);
    touch(&screen, "Clock", &mut device);
    assert!(touch(&screen, "Time Zone", &mut device));
    let texts = draw(&screen).texts;
    assert!(texts.iter().any(|text| text.ends_with(" 20")) && texts.contains(&"3 of 7".into()), "{texts:?}");
}

#[test]
fn what_picco_does_without_is_not_there() {
    let mut device = Fake { without: Some(Setting::LightOnWake), is_plain: true, ..Fake::default() };
    let screen = Screen::new(&mut device);
    let texts = draw(&screen).texts;
    assert!(!texts.contains(&"Remote".into()) && !texts.contains(&"Clock".into()), "{texts:?}");
    touch(&screen, "Display", &mut device);
    assert!(!draw(&screen).texts.contains(&"Light on Wake".into()));
}

#[test]
fn what_is_only_read_cannot_be_touched() {
    let mut device = Fake::default();
    let screen = Screen::new(&mut device);
    touch(&screen, "About", &mut device);
    let page = draw(&screen);
    assert!(page.texts.contains(&"1.2.3".into()));
    assert_eq!(page.touch.len(), 1, "only the step back");
}

#[test]
fn the_keys_go_through_the_lines() {
    let mut device = Fake::default();
    let screen = Screen::new(&mut device);
    for input in [Input::Next, Input::Confirm, Input::Next, Input::Next, Input::Confirm] {
        assert!(screen.input(input, &mut device));
    }
    assert!(draw(&screen).texts.contains(&"Auto-Sleep".into()));
    assert!(draw(&screen).texts.contains(&"30 min".into()));
}

#[test]
fn a_page_fits_on_a_screen_that_is_turned() {
    let wide = Rect::new(0, 48, 800, 432);
    let mut device = Fake::default();
    let screen = Screen::new(&mut device);
    let mut page = Page::on(wide);
    show(&screen, &mut page, wide);
    assert!(page.texts.contains(&"Display".into()));
}
