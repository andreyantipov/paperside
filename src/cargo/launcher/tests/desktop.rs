use std::borrow::Cow;

use launcher::desktop::{Desktop, Launcher};
use paperside_ui::app::{App, Badge, Input};
use paperside_ui::canvas::{Icon, Image};
use paperside_ui::navigation::{app_icon::AppIcon, dock::Dock};
use paperside_ui::testing::{Page, SCREEN};

const fn app(id: &'static str, name: &'static str, icon: Image) -> App {
    App { id: Cow::Borrowed(id), name: Cow::Borrowed(name), icon, actions: Vec::new(), badge: Badge::None, today: None }
}

const APPS: [App; 6] = [
    app("books", "Books", Image::Icon(Icon::Books)),
    app("sync", "Sync", Image::Icon(Icon::Sync)),
    app("settings", "Settings", Image::Icon(Icon::Settings)),
    app("app", "A long name of an app", Image::Icon(Icon::List)),
    app("night", "Night", Image::Icon(Icon::Night)),
    app("home", "Home", Image::Icon(Icon::Home)),
];

/// What was done is in `log`.
struct Fake {
    apps: Vec<App>,
    dock: Vec<String>,
    cells: Vec<String>,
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
    fn cells(&mut self) -> Vec<String> {
        self.cells.clone()
    }
    fn set_cells(&mut self, ids: &[String]) {
        self.cells = ids.into();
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
    Fake { apps: APPS.into(), dock, cells: Vec::new(), log: Vec::new() }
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
    let value = page.touched(item).unwrap_or_else(|| panic!("{item} is not in {:?}", page.texts));
    assert!(desktop.input(Input::Tap(value), fake));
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
    choose(&desktop, 5, "Unpin", &mut fake);
    assert!(fake.dock.is_empty(), "nobody has to have a dock");
    assert_eq!(draw(&desktop).touch.len(), APPS.len());
}

/// The middle of the icon in this cell, and of this one of so many in the dock.
fn cell(at: usize) -> (i16, i16) {
    let place = AppIcon::place(at, SCREEN);
    (place.x + AppIcon::TILE / 2, place.y + AppIcon::TILE / 2)
}
fn docked(at: usize, count: usize) -> (i16, i16) {
    let place = Dock::tile(at, count, SCREEN);
    (place.x + AppIcon::TILE / 2, place.y + AppIcon::TILE / 2)
}

/// Holds an app and goes over these points with it.
fn carry(desktop: &Desktop, app: usize, way: &[(i16, i16)], fake: &mut Fake) {
    let value = draw(desktop).touch[app].1;
    desktop.input(Input::Hold(value), fake);
    for point in way {
        desktop.drag(*point);
        draw(desktop);
    }
    assert!(desktop.let_go(fake));
}

#[test]
fn an_app_stays_in_the_cell_where_it_is_let_go() {
    let mut fake = fake(ids(&APPS[..4]));
    let desktop = Desktop::new(&mut fake);
    carry(&desktop, 0, &[cell(5), cell(11)], &mut fake);
    let places = |fake: &Fake| {
        let taken = fake.cells.iter().enumerate().filter(|(_, id)| !id.is_empty());
        taken.map(|(at, id)| (at, id.clone())).collect::<Vec<_>>()
    };
    // The other one does not move up.
    assert_eq!(places(&fake), [(1, "home".into()), (11, "night".into())]);
    // It is the same after a start.
    let desktop = Desktop::new(&mut fake);
    let x = |page: &Page, at: usize| page.touch[at].0.x;
    assert_eq!(x(&draw(&desktop), 1) - x(&draw(&desktop), 0), 2 * AppIcon::STEP);

    // Where one stands already, it makes room.
    carry(&desktop, 1, &[cell(1)], &mut fake);
    assert_eq!(places(&fake), [(1, "night".into()), (2, "home".into())]);
    assert_eq!(fake.log, [""; 0], "nothing was opened");
}

#[test]
fn an_app_is_carried_into_the_dock_and_out_of_it() {
    let mut fake = fake(ids(&APPS[..3]));
    let desktop = Desktop::new(&mut fake);
    carry(&desktop, 1, &[cell(9), docked(0, 4)], &mut fake);
    assert_eq!(fake.dock, ["night", "books", "sync", "settings"]);
    // Now it is full, so what is let go of there goes to the nearest cell.
    carry(&desktop, 0, &[docked(1, 4)], &mut fake);
    assert_eq!(fake.dock.len(), Dock::MOST);
    assert!(fake.cells.contains(&"app".into()));
    // Within it they change places.
    let first = draw(&desktop).touch.len() - Dock::MOST;
    carry(&desktop, first, &[docked(3, 4)], &mut fake);
    assert_eq!(fake.dock, ["books", "sync", "settings", "night"]);
    carry(&desktop, first + 3, &[cell(6)], &mut fake);
    assert_eq!((fake.dock.len(), &*fake.cells[6]), (3, "night"));
}

#[test]
fn a_finger_that_stays_leaves_the_menu() {
    let mut fake = fake(ids(&APPS[..3]));
    let desktop = Desktop::new(&mut fake);
    assert!(!desktop.drag(cell(3)), "nothing is held");
    assert!(desktop.input(Input::Hold(0), &mut fake));
    assert!(!desktop.let_go(&mut fake));
    assert!(draw(&desktop).texts.contains(&"Pin".into()));
    assert!(fake.cells.is_empty());
}

#[test]
fn a_full_dock_takes_no_more() {
    let mut fake = fake(ids(&APPS[..4]));
    let desktop = Desktop::new(&mut fake);
    // There is nothing to choose, and it can still be carried.
    assert!(!desktop.input(Input::Hold(0), &mut fake));
    assert!(!draw(&desktop).texts.contains(&"Pin".into()));
    assert!(desktop.drag(cell(7)));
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
            let value = draw(&desktop).touch[app].1;
            assert!(desktop.input(Input::Hold(value), &mut fake));
            let close = draw(&desktop).touch[0].1;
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
