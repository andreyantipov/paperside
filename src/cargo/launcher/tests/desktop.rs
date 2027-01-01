use launcher::desktop::Desktop;
use launcher::dock::{self, Launcher};
use paperside_ui::app::{App, Input};
use paperside_ui::canvas::{Icon, Rect};
use paperside_ui::testing::{Page, SCREEN};

const APPS: [App; 6] = [
    App { name: "Books", icon: Icon::Books },
    App { name: "Sync", icon: Icon::Sync },
    App { name: "Settings", icon: Icon::Settings },
    App { name: "A long name of an app", icon: Icon::List },
    App { name: "Night", icon: Icon::Night },
    App { name: "Touch", icon: Icon::Touch },
];

/// The apps that were opened, and `None` for a dock that was put away.
#[derive(Default)]
struct Apps(Vec<Option<usize>>);

impl Launcher for Apps {
    fn open_app(&mut self, app: usize) {
        self.0.push(Some(app));
    }
    fn close(&mut self) {
        self.0.push(None);
    }
}

#[test]
fn the_desktop_shows_every_app_by_its_name() {
    let (desktop, mut apps, mut page) = (Desktop::new(&APPS), Apps::default(), Page::default());
    desktop.draw(&mut page, SCREEN);
    assert_eq!(page.problems(), [""; 0]);
    assert_eq!(page.texts, APPS.map(|app| app.name));
    for (_, value) in &page.touch {
        assert!(!desktop.input(Input::Tap(*value), &mut apps));
    }
    assert_eq!(apps.0, [0, 1, 2, 3, 4, 5].map(Some));
}

#[test]
fn the_buttons_go_through_the_apps() {
    let (desktop, mut apps) = (Desktop::new(&APPS), Apps::default());
    assert!(!desktop.input(Input::Confirm, &mut apps));
    for (input, app) in
        [(Input::Next, 0), (Input::Next, 1), (Input::Previous, 0), (Input::Previous, 5), (Input::Next, 0)]
    {
        assert!(desktop.input(input, &mut apps));
        desktop.input(Input::Confirm, &mut apps);
        assert_eq!(apps.0.last(), Some(&Some(app)));
    }
    let mut page = Page::default();
    desktop.draw(&mut page, SCREEN);
    assert_eq!(page.problems(), [""; 0]);
}

#[test]
fn the_dock_comes_over_an_app() {
    for screen in [SCREEN, Rect::new(0, 40, 800, 440)] {
        // It has no room for more than five.
        for (count, shown) in [(1, 1), (3, 3), (5, 5), (6, 5)] {
            let mut page = Page::on(screen);
            dock::draw(&mut page, screen, &APPS[..count], 0);
            assert_eq!(page.problems(), [""; 0]);
            let mut apps = Apps::default();
            for (_, value) in &page.touch {
                dock::touch(*value, &mut apps);
            }
            assert_eq!(apps.0, [None].into_iter().chain((0..shown).map(Some)).collect::<Vec<_>>());
        }
    }
}
