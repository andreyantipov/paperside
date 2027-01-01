use launcher::asleep::{self, Rest};
use launcher::system::{System, draw, touch};
use paperside_ui::canvas::Rect;
use paperside_ui::testing::{Page, SCREEN};

#[derive(Default)]
struct Fake(Vec<&'static str>);

impl System for Fake {
    fn open_settings(&mut self) {
        self.0.push("settings");
    }
    fn sleep(&mut self) {
        self.0.push("sleep");
    }
    fn ask(&mut self) {
        self.0.push("ask");
    }
    fn power_off(&mut self) {
        self.0.push("off");
    }
    fn close(&mut self) {
        self.0.push("close");
    }
}

#[test]
fn each_line_does_what_it_says() {
    for screen in [SCREEN, Rect::new(0, 40, 800, 440)] {
        let mut page = Page::on(screen);
        draw(&mut page, screen, false);
        assert_eq!(page.problems(), [""; 0]);
        assert_eq!(page.texts, ["Settings", "Sleep", "Power Off"]);
        let mut done = Fake::default();
        for (_, value) in &page.touch {
            touch(*value, &mut done);
        }
        assert_eq!(done.0, ["settings", "sleep", "ask", "close"]);
    }
}

#[test]
fn power_off_needs_a_second_touch_somewhere_else() {
    for screen in [SCREEN, Rect::new(0, 40, 800, 440)] {
        let (mut menu, mut alert) = (Page::on(screen), Page::on(screen));
        draw(&mut menu, screen, false);
        draw(&mut alert, screen, true);
        assert_eq!(alert.problems(), [""; 0]);
        let mut done = Fake::default();
        for (_, value) in &alert.touch {
            touch(*value, &mut done);
        }
        assert_eq!(done.0, ["close", "off"]);
        let (first, second) = (menu.touch[2].0, alert.touch[1].0);
        assert!(second.x >= first.right() || second.y >= first.bottom(), "{first:?} {second:?}");
    }
}

#[test]
fn the_band_of_a_screen_that_sleeps_has_room_for_all() {
    for width in [480, 800] {
        for rest in [Rest::Charging(0), Rest::Charging(63), Rest::Charged, Rest::Updating(40), Rest::Off] {
            let band = Rect::new(0, 400, width, asleep::HEIGHT);
            let mut page = Page::on(Rect::new(0, 0, width, 480));
            asleep::draw(&mut page, band, rest);
            assert_eq!(page.touch.len(), 0);
            assert_eq!(page.texts.len(), 2, "{:?}", page.texts);
        }
    }
}
