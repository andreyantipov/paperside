use paperside_ui::app::Input;
use paperside_ui::canvas::Rect;
use paperside_ui::navigation::window::show;
use paperside_ui::testing::{Page, SCREEN};
use settings_app::live::{ACTION, Live};
use settings_app::remote::{Event, KEYS, Peer, Remote, Remotes, State};
use settings_app::update::{Answer, Update, Updater};
use settings_app::wifi::{Network, Radio, Wifi};
use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

/// What the device is, for the test and the page at the same time.
#[derive(Default)]
struct Air {
    now: u32,
    near: Vec<&'static str>,
    open: Vec<&'static str>,
    known: Vec<(String, String)>,
    /// The right password of every network that has one.
    password: &'static str,
    tries: Option<(String, bool)>,
    joined: Option<String>,
    looks: bool,
    asked: Vec<String>,
    typed: Option<String>,
    newer: Option<Answer>,
    installs: usize,
    closed: bool,
}

#[derive(Clone, Default)]
struct Fake(Rc<RefCell<Air>>);

impl Radio for Fake {
    fn now(&self) -> u32 {
        self.0.borrow().now
    }
    fn look(&mut self) -> bool {
        self.0.borrow_mut().looks = true;
        true
    }
    fn seen(&mut self) -> Option<Vec<Network>> {
        let air = self.0.borrow();
        let network = |name: &&str| Network { name: (*name).into(), is_locked: !air.open.contains(name) };
        Some(air.near.iter().map(network).collect())
    }
    fn joined(&self) -> Option<String> {
        self.0.borrow().joined.clone()
    }
    fn join(&mut self, name: &str, password: Option<&str>) {
        let mut air = self.0.borrow_mut();
        let kept = air.known.iter().find(|(known, _)| known == name).map(|(_, password)| password.clone());
        let password = password.map(String::from).or(kept).unwrap_or_default();
        let works = air.open.contains(&name) || password == air.password;
        air.joined = None;
        air.tries = Some((name.into(), works));
    }
    fn has_failed(&self) -> bool {
        matches!(self.0.borrow().tries, Some((_, false)))
    }
    fn give_up(&mut self) {
        let mut air = self.0.borrow_mut();
        (air.tries, air.joined) = (None, None);
    }
    fn knows(&self, name: &str) -> bool {
        self.0.borrow().known.iter().any(|(known, _)| known == name)
    }
    fn keep(&mut self, name: &str, password: &str) {
        if !password.is_empty() {
            self.forget(name);
            self.0.borrow_mut().known.push((name.into(), password.into()));
        }
    }
    fn forget(&mut self, name: &str) {
        self.0.borrow_mut().known.retain(|(known, _)| known != name);
    }
    fn ask(&mut self, title: &str) {
        self.0.borrow_mut().asked.push(title.into());
    }
    fn typed(&mut self) -> Option<String> {
        self.0.borrow_mut().typed.take()
    }
    fn close(&mut self) {
        self.0.borrow_mut().closed = true;
    }
}

impl Updater for Fake {
    fn version(&self) -> String {
        "1.2.3".into()
    }
    fn ask_newest(&mut self) {}
    fn install(&mut self) {
        self.0.borrow_mut().installs += 1;
        self.0.borrow_mut().newer = Some(Answer::Trouble("The update is damaged".into()));
    }
    fn answer(&mut self) -> Option<Answer> {
        self.0.borrow_mut().newer.take()
    }
}

impl Fake {
    fn new(near: &[&'static str]) -> Self {
        let fake = Self::default();
        fake.0.borrow_mut().near = near.into();
        fake.0.borrow_mut().password = "secret";
        fake
    }
    fn knowing(self, name: &str, password: &str) -> Self {
        self.0.borrow_mut().known.push((name.into(), password.into()));
        self
    }
    /// The network answers, if it does.
    fn answers(&self) {
        let mut air = self.0.borrow_mut();
        if let Some((name, true)) = air.tries.clone() {
            air.joined = Some(name);
        }
    }
    fn write(&self, text: &str, page: &mut dyn Live) {
        self.0.borrow_mut().typed = Some(text.into());
        page.input(Input::Typed);
    }
}

fn draw(screen: &dyn Live) -> Page {
    let mut page = Page::default();
    show(screen, &mut page, SCREEN);
    assert_eq!(page.problems(), [""; 0], "{:?}", page.texts);
    page
}

fn value(screen: &dyn Live, words: &str) -> usize {
    let page = draw(screen);
    page.touched(words).unwrap_or_else(|| panic!("{words} cannot be touched among {:?}", page.texts))
}

fn touch(screen: &mut dyn Live, words: &str) -> bool {
    let value = value(screen, words);
    screen.input(Input::Tap(value))
}

fn hold(screen: &mut dyn Live, words: &str) -> bool {
    let value = value(screen, words);
    screen.input(Input::Hold(value))
}

fn has(screen: &dyn Live, words: &str) -> bool {
    draw(screen).texts.contains(&words.into())
}

#[test]
fn a_network_is_joined_with_what_is_written() {
    let fake = Fake::new(&["Home", "Cafe", "Home"]);
    let mut wifi = Wifi::new(fake.clone());
    assert!(has(&wifi, "Looking around"));
    assert!(wifi.poll());
    assert_eq!(draw(&wifi).texts, ["Home", "Cafe", "Other", "Wi-Fi"]);
    assert!(!wifi.poll(), "nothing is different");
    touch(&mut wifi, "Home");
    assert_eq!(fake.0.borrow().asked, ["Password"]);
    fake.write("secret", &mut wifi);
    assert!(has(&wifi, "Joining"));
    fake.answers();
    assert!(wifi.poll());
    assert!(!has(&wifi, "Joining"));
    assert_eq!(fake.0.borrow().known, [("Home".into(), "secret".into())]);
}

#[test]
fn a_wrong_password_is_asked_for_again_and_not_kept() {
    let fake = Fake::new(&["Home"]);
    let mut wifi = Wifi::new(fake.clone());
    wifi.poll();
    touch(&mut wifi, "Home");
    fake.write("wrong", &mut wifi);
    fake.0.borrow_mut().now += 2_000;
    assert!(wifi.poll());
    assert!(has(&wifi, "No Answer"));
    assert!(fake.0.borrow().known.is_empty());
    touch(&mut wifi, "Home");
    assert_eq!(fake.0.borrow().asked.len(), 2);
}

#[test]
fn a_network_that_says_nothing_is_given_up() {
    let fake = Fake::new(&["Home"]).knowing("Home", "secret");
    let mut wifi = Wifi::new(fake.clone());
    wifi.poll();
    assert!(has(&wifi, "Joining"), "a known one is joined at once");
    fake.0.borrow_mut().now += 20_000;
    assert!(wifi.poll());
    assert!(has(&wifi, "No Answer"));
}

#[test]
fn a_network_without_a_password_asks_for_none() {
    let fake = Fake::new(&["Cafe"]);
    fake.0.borrow_mut().open.push("Cafe");
    let mut wifi = Wifi::new(fake.clone());
    wifi.poll();
    assert!(touch(&mut wifi, "Cafe"));
    assert!(fake.0.borrow().asked.is_empty());
}

#[test]
fn a_network_that_hides_is_found_by_its_name() {
    let fake = Fake::new(&[]);
    let mut wifi = Wifi::new(fake.clone());
    assert!(!wifi.poll(), "the radio can still be busy");
    fake.0.borrow_mut().now += 6_000;
    assert!(wifi.poll());
    touch(&mut wifi, "Other");
    fake.write("Hidden", &mut wifi);
    fake.write("secret", &mut wifi);
    assert_eq!(fake.0.borrow().asked, ["Name of the network", "Password"]);
    fake.answers();
    wifi.poll();
    assert_eq!(fake.0.borrow().known.len(), 1);
    assert!(has(&wifi, "Hidden"));
}

#[test]
fn a_network_is_forgotten_after_a_question() {
    let fake = Fake::new(&["Home"]).knowing("Home", "secret");
    let mut wifi = Wifi::new(fake.clone());
    wifi.poll();
    fake.answers();
    wifi.poll();
    assert!(hold(&mut wifi, "Home"));
    touch(&mut wifi, "Forget");
    assert_eq!(fake.0.borrow().known.len(), 1);
    touch(&mut wifi, "Forget");
    assert!(fake.0.borrow().known.is_empty() && fake.0.borrow().joined.is_none());
}

#[test]
fn many_networks_with_long_names_keep_to_the_grid() {
    let names: Vec<&'static str> =
        (0..20).map(|at| &*Box::leak(format!("The network of the neighbours {at}").into_boxed_str())).collect();
    let fake = Fake::new(&names).knowing("The network of the neighbours 7", "secret");
    let mut wifi = Wifi::new(fake);
    wifi.poll();
    assert!(draw(&wifi).texts[1].ends_with(" 7"), "a known one comes first");
    while wifi.input(Input::Turn { forward: true }) {
        draw(&wifi);
    }
    assert!(has(&wifi, "3 of 3"));
}

#[test]
fn an_update_is_found_and_installed() {
    let fake = Fake::new(&["Home"]).knowing("Home", "secret");
    fake.0.borrow_mut().newer = Some(Answer::Newer("1.3.0".into()));
    let mut update = Update::new(fake.clone());
    update.poll();
    assert!(has(&update, "Looking for a newer one"));
    fake.answers();
    assert!(update.poll());
    draw(&update);
    assert!(update.poll());
    assert!(has(&update, "Paperside 1.3.0") && has(&update, "Picco has 1.2.3"));
    assert!(touch(&mut update, "Install"));
    assert_eq!(fake.0.borrow().installs, 1);
    assert!(has(&update, "It is on its way") && update.poll());
    assert!(has(&update, "The update is damaged"));
    assert!(touch(&mut update, "Try Again"));
    assert!(has(&update, "Looking for a newer one"));
}

#[test]
fn without_a_network_it_names_the_phone() {
    let fake = Fake::new(&["Cafe"]);
    let mut update = Update::new(fake.clone());
    fake.0.borrow_mut().now += 6_000;
    assert!(update.poll());
    assert!(draw(&update).texts.iter().any(|text| text.contains("phone")));
    assert!(!update.input(Input::Back));
    assert!(fake.0.borrow().closed);
}

#[test]
fn the_newest_one_needs_nothing() {
    let fake = Fake::new(&["Home"]).knowing("Home", "secret");
    fake.0.borrow_mut().newer = Some(Answer::Newest);
    let mut update = Update::new(fake.clone());
    update.poll();
    fake.answers();
    while !has(&update, "It is the newest one") {
        update.poll();
    }
    assert!(draw(&update).touched("Paperside 1.2.3").is_none());
}

/// A remote, and what was done to it.
#[derive(Default)]
struct Clicker {
    state: State,
    now: u32,
    events: VecDeque<Event>,
    taught: [Option<(u32, bool)>; KEYS.len()],
    closed: bool,
}

#[derive(Clone, Default)]
struct Hand(Rc<RefCell<Clicker>>);

impl Remotes for Hand {
    fn state(&mut self) -> State {
        self.0.borrow().state.clone()
    }
    fn turn(&mut self, on: bool) {
        self.0.borrow_mut().state.on = on;
    }
    fn link(&mut self, peer: &Peer) {
        let state = &mut self.0.borrow_mut().state;
        state.linked = Some(peer.address.clone());
        state.own.push(peer.clone());
    }
    fn forget(&mut self, address: &str) {
        let state = &mut self.0.borrow_mut().state;
        state.linked = None;
        state.own.retain(|peer| peer.address != address);
    }
    fn key(&mut self, key: usize) -> Option<String> {
        self.0.borrow().taught[key].map(|(code, is_held)| format!("{code}{}", if is_held { " held" } else { "" }))
    }
    fn clear(&mut self, key: usize) {
        self.0.borrow_mut().taught[key] = None;
    }
    fn teach(&mut self, key: usize, code: u32, is_held: bool) {
        self.0.borrow_mut().taught[key] = Some((code, is_held));
    }
    fn event(&mut self) -> Option<Event> {
        self.0.borrow_mut().events.pop_front()
    }
    fn now(&self) -> u32 {
        self.0.borrow().now
    }
    fn close(&mut self) {
        self.0.borrow_mut().closed = true;
    }
}

impl Hand {
    /// With this one linked already.
    fn with(peer: &Peer) -> Self {
        let mut hand = Self::default();
        hand.turn(true);
        hand.link(peer);
        hand
    }
    fn presses(&self, code: u32, from: u32, to: u32) {
        let event = |is_down, at| Event { code, is_down, at, is_rest: false };
        self.0.borrow_mut().events.extend([event(true, from), event(false, to)]);
    }
}

fn clicker() -> Peer {
    Peer { address: "1".into(), name: "A clicker with a very long name of its own".into() }
}

#[test]
fn a_remote_is_linked_and_forgotten() {
    let hand = Hand::default();
    let mut remote = Remote::new(hand.clone());
    assert!(has(&remote, "Turn pages from afar"));
    // The title has the same name.
    remote.input(Input::Tap(0));
    assert!(has(&remote, "Looking for remotes"));
    hand.0.borrow_mut().state.near.push(clicker());
    assert!(remote.poll());
    assert!(!remote.poll(), "nothing is different");
    touch(&mut remote, &clicker().name);
    assert!(!has(&remote, "New"));
    hold(&mut remote, &clicker().name);
    touch(&mut remote, "Forget");
    touch(&mut remote, "Forget");
    assert!(hand.0.borrow().state.own.is_empty());
    remote.input(Input::Back);
    assert!(hand.0.borrow().closed);
}

#[test]
fn a_remote_learns_what_its_keys_do() {
    let hand = Hand::with(&clicker());
    let mut remote = Remote::new(hand.clone());
    touch(&mut remote, "Keys");
    hand.presses(1, 0, 100);
    touch(&mut remote, "Next Page");
    assert!(!remote.poll() && has(&remote, "Press a Key"), "what was pressed before is no answer");
    hand.presses(7, 5_000, 5_100);
    assert!(remote.poll());
    touch(&mut remote, "Back");
    hand.presses(7, 6_000, 7_000);
    assert!(remote.poll());
    assert!(has(&remote, "7") && has(&remote, "7 held"));
    hold(&mut remote, "Back");
    touch(&mut remote, "Clear");
    assert!(!has(&remote, "7 held"));
    assert!(remote.input(Input::Back) && has(&remote, "Keys"));
}

#[test]
fn a_remote_that_says_nothing_is_not_waited_for() {
    let hand = Hand::with(&clicker());
    let mut remote = Remote::new(hand.clone());
    touch(&mut remote, "Keys");
    touch(&mut remote, "Menu");
    hand.0.borrow_mut().now += 20_000;
    assert!(remote.poll());
    assert!(!has(&remote, "Press a Key"));
}

#[test]
fn a_remote_that_goes_away_takes_its_keys_along() {
    let hand = Hand::with(&clicker());
    let mut remote = Remote::new(hand.clone());
    touch(&mut remote, "Keys");
    hand.0.borrow_mut().state.linked = None;
    assert!(remote.poll());
    assert!(has(&remote, "Known"));
}

#[test]
fn all_of_them_fit_on_a_screen_that_is_turned() {
    let wide = Rect::new(0, 48, 800, 432);
    let fake = Fake::new(&["Home"]);
    let mut wifi = Wifi::new(fake.clone());
    wifi.poll();
    for screen in [&wifi as &dyn Live, &Update::new(fake), &Remote::new(Hand::default())] {
        let mut page = Page::on(wide);
        show(screen, &mut page, wide);
        assert!(page.touched("Wi-Fi").or(page.touched("Software Update")).or(page.touched("Remote")).is_some());
    }
    assert!(wifi.input(Input::Tap(ACTION)));
}
