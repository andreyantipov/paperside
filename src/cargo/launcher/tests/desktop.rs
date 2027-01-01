use launcher::desktop::{Desktop, Launcher};
use paperside_ui::app::{App, Badge, Input};
use paperside_ui::canvas::Icon;
use paperside_ui::testing::{Page, SCREEN};

const APPS: [App; 6] = [
    App::built_in("books", "Books", Icon::Books),
    App::built_in("sync", "Sync", Icon::Sync),
    App::built_in("settings", "Settings", Icon::Settings),
    App::built_in("app", "A long name of an app", Icon::List),
    App::built_in("night", "Night", Icon::Night),
    App::built_in("home", "Home", Icon::Home),
];

/// What was done is in `log`.
struct Fake {
    apps: Vec<App>,
    dock: Vec<String>,
    order: Vec<String>,
    log: Vec<String>,
}

impl Launcher for Fake {
    fn apps(&mut self) -> Vec<App> {
        self.apps.clone()
    }
    fn dock(&mut self) -> Vec<String> {
        self.dock.clone()
    }
    fn set_dock(&mut self, ids: &[String]) {
        self.dock = ids.into();
    }
    fn order(&mut self) -> Vec<String> {
        self.order.clone()
    }
    fn set_order(&mut self, ids: &[String]) {
        self.order = ids.into();
    }
    fn open_app(&mut self, id: &str) {
        self.log.push(id.into());
    }
    fn act(&mut self, id: &str, action: usize) {
        self.log.push(format!("{id} {action}"));
    }
}

fn ids(apps: &[App]) -> Vec<String> {
    apps.iter().map(|app| app.id.to_string()).collect()
}

fn fake(dock: Vec<String>) -> Fake {
    Fake { apps: APPS.into(), dock, order: Vec::new(), log: Vec::new() }
}

fn draw(desktop: &Desktop) -> Page {
    let mut page = Page::default();
    desktop.draw(&mut page, SCREEN);
    assert_eq!(page.problems(), [""; 0]);
    page
}

#[test]
fn each_app_is_on_the_desktop_or_in_the_dock() {
    for (docked, shown) in [(0, 0), (1, 1), (3, 3), (4, 4), (6, 4)] {
        let mut fake = fake(ids(&APPS[..docked]));
        let desktop = Desktop::new(&mut fake);
        let page = draw(&desktop);
        // In the dock there are no names.
        assert_eq!(page.texts, APPS[shown..].iter().map(|app| &*app.name).collect::<Vec<_>>());
        for (_, value) in &page.touch {
            assert!(!desktop.input(Input::Tap(*value), &mut fake));
        }
        assert_eq!(fake.log, [ids(&APPS[shown..]), ids(&APPS[..shown])].concat());
    }
}

#[test]
fn what_is_gone_leaves_the_dock() {
    let desktop = Desktop::new(&mut fake(vec!["gone".into(), "sync".into()]));
    assert_eq!(draw(&desktop).touch.len(), APPS.len());
}

/// Holds the app with this number and touches a line of its menu.
fn choose(desktop: &Desktop, app: usize, item: &str, fake: &mut Fake) {
    let value = draw(desktop).touch[app].1;
    assert!(desktop.input(Input::Hold(value), fake));
    let page = draw(desktop);
    let words: Vec<_> = page.texts.iter().filter(|text| !APPS.iter().any(|app| app.name == **text)).collect();
    let at = words.iter().position(|text| *text == item).unwrap_or_else(|| panic!("{item} is not in {words:?}"));
    assert!(desktop.input(Input::Tap(page.touch[at].1), fake));
}

#[test]
fn an_app_goes_into_the_dock_and_out_of_it() {
    let mut fake = fake(ids(&APPS[..2]));
    let desktop = Desktop::new(&mut fake);
    choose(&desktop, 1, "Pin", &mut fake);
    assert_eq!(fake.dock, [APPS[0].id.clone(), APPS[1].id.clone(), APPS[3].id.clone()]);
    // Those in the dock come last.
    choose(&desktop, 3, "Unpin", &mut fake);
    assert_eq!(fake.dock, [APPS[1].id.clone(), APPS[3].id.clone()]);
    choose(&desktop, 5, "Unpin", &mut fake);
    assert!(!desktop.input(Input::Hold(5), &mut fake), "the last one stays");
}

#[test]
fn an_app_gets_the_place_that_is_touched() {
    let mut fake = fake(ids(&APPS[..3]));
    let desktop = Desktop::new(&mut fake);
    let names = |page: &Page| page.texts.iter().take(3).cloned().collect::<Vec<_>>();
    let name = |at: usize| APPS[at].name.to_string();

    choose(&desktop, 0, "Move", &mut fake);
    // Only where it can go: those in the dock are not touched by mistake.
    assert_eq!(draw(&desktop).touch.len(), 3);
    assert!(desktop.input(Input::Tap(2), &mut fake));
    assert_eq!(names(&draw(&desktop)), [name(4), name(5), name(3)]);
    assert_eq!(fake.order, ids(&[APPS[4].clone(), APPS[5].clone(), APPS[3].clone()]));

    choose(&desktop, 5, "Move", &mut fake);
    assert!(desktop.input(Input::Tap(3), &mut fake));
    assert_eq!(fake.dock, ids(&[APPS[2].clone(), APPS[0].clone(), APPS[1].clone()]));

    // The buttons stay beside it as well.
    choose(&desktop, 3, "Move", &mut fake);
    for input in [Input::Previous, Input::Previous, Input::Confirm] {
        assert!(desktop.input(input, &mut fake));
        draw(&desktop);
    }
    assert_eq!(fake.dock, ids(&[APPS[0].clone(), APPS[2].clone(), APPS[1].clone()]));
    assert_eq!(fake.log, [""; 0], "nothing was opened");
}

#[test]
fn a_move_can_be_given_up() {
    let mut fake = fake(ids(&APPS[..3]));
    let desktop = Desktop::new(&mut fake);
    for input in [Input::Tap(0), Input::Back, Input::Changed] {
        choose(&desktop, 0, "Move", &mut fake);
        assert!(desktop.input(input, &mut fake));
        assert_eq!(draw(&desktop).touch.len(), APPS.len());
    }
    assert!(fake.order.is_empty());
}

#[test]
fn a_full_dock_takes_no_more() {
    let mut fake = fake(ids(&APPS[..4]));
    let desktop = Desktop::new(&mut fake);
    assert!(desktop.input(Input::Hold(0), &mut fake));
    let page = draw(&desktop);
    assert!(page.texts.contains(&"Move".into()) && !page.texts.contains(&"Pin".into()));
}

#[test]
fn a_menu_has_the_actions_of_the_app_and_goes_away() {
    for dock in [1, 4] {
        let mut fake = fake(ids(&APPS[..dock]));
        for app in &mut fake.apps {
            app.actions = vec!["One".into(), "Two".into()];
        }
        let desktop = Desktop::new(&mut fake);
        for app in 0..APPS.len() {
            choose(&desktop, app, "Two", &mut fake);
            assert!(desktop.input(Input::Hold(app), &mut fake));
            let close = draw(&desktop).touch.last().unwrap().1;
            assert!(desktop.input(Input::Tap(close), &mut fake));
            assert_eq!(draw(&desktop).touch.len(), APPS.len());
        }
        assert_eq!(fake.log.len(), APPS.len());
        assert!(fake.log.contains(&"settings 1".into()));
    }
}

#[test]
fn an_app_that_comes_or_goes_is_seen_at_once() {
    let mut fake = fake(ids(&APPS[..1]));
    let desktop = Desktop::new(&mut fake);
    assert!(desktop.input(Input::Hold(0), &mut fake));
    fake.apps.truncate(2);
    assert!(desktop.input(Input::Changed, &mut fake));
    assert_eq!(draw(&desktop).touch.len(), 2);
}

#[test]
fn badges_keep_to_the_grid() {
    let mut fake = fake(ids(&APPS[..3]));
    let badges = [Badge::Dot, Badge::Count(1), Badge::Count(100), Badge::Count(12), Badge::Off, Badge::None];
    for (app, badge) in fake.apps.iter_mut().zip(badges) {
        app.badge = badge;
    }
    assert!(draw(&Desktop::new(&mut fake)).texts.contains(&"99+".into()));
}

#[test]
fn the_buttons_go_through_the_apps_and_the_dock() {
    let mut fake = fake(ids(&APPS[4..]));
    let desktop = Desktop::new(&mut fake);
    assert!(!desktop.input(Input::Confirm, &mut fake));
    for (input, app) in
        [(Input::Next, 0), (Input::Next, 1), (Input::Previous, 0), (Input::Previous, 5), (Input::Next, 0)]
    {
        assert!(desktop.input(input, &mut fake));
        desktop.input(Input::Confirm, &mut fake);
        assert_eq!(fake.log.last().unwrap(), &*APPS[app].id);
    }
    draw(&desktop);
}
