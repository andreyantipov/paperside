//! Picco, a phone and the networks around them, a quarter of a second at a time.

use sync_app::networks::{Moment, Networks, Radio};

const HOME: &str = "Home";
const STEP: u32 = 250;

#[derive(Default)]
struct Air {
    now: u32,
    around: Vec<&'static str>,
    /// The password is wrong.
    refuses: bool,
    known: usize,
    joined: Option<String>,
    trying: Option<(String, u32)>,
    looking: Option<u32>,
    own: bool,
    phones: usize,
    /// Whatever would throw a phone out of the network of Picco.
    disturbed: usize,
    meeting_place: String,
    noted: Vec<String>,
}

impl Air {
    fn disturb(&mut self) {
        self.disturbed += usize::from(self.own && self.phones > 0);
    }
}

impl Radio for Air {
    fn now(&self) -> u32 {
        self.now
    }
    fn joined(&self) -> Option<String> {
        self.joined.clone()
    }
    fn known(&self) -> usize {
        self.known
    }
    fn look(&mut self) -> bool {
        self.disturb();
        self.looking = Some(self.now);
        true
    }
    fn found(&mut self) -> Option<Vec<String>> {
        self.looking.filter(|since| self.now - since > 2000)?;
        Some(self.around.iter().map(|name| (*name).to_owned()).collect())
    }
    fn join(&mut self, name: &str) {
        self.disturb();
        self.trying = Some((name.into(), self.now));
    }
    fn give_up(&mut self) {
        self.trying = None;
    }
    fn note_joined(&mut self, name: &str) {
        self.noted.push(name.into());
    }
    fn open(&mut self) -> bool {
        assert!(!self.own);
        self.own = true;
        true
    }
    fn close(&mut self) {
        assert!(self.own);
        self.disturb();
        self.own = false;
    }
    fn phones(&self) -> usize {
        self.phones
    }
    fn meeting_place(&self) -> String {
        self.meeting_place.clone()
    }
    fn set_meeting_place(&mut self, name: &str) {
        self.meeting_place = name.into();
    }
}

struct World {
    air: Air,
    networks: Networks,
    moment: Moment,
}

impl World {
    fn new(air: Air) -> Self {
        Self { networks: Networks::new(&air), air, moment: Moment::default() }
    }

    fn wait(&mut self, seconds: u32) {
        for _ in 0..seconds * 1000 / STEP {
            self.air.now += STEP;
            if let Some((name, since)) = self.air.trying.clone()
                && !self.air.refuses
                && self.air.now - since > 3000
            {
                self.air.trying = None;
                self.air.joined = Some(name);
            }
            self.networks.update(self.moment, &mut self.air);
            assert_eq!(self.networks.is_open(), self.air.own);
        }
    }
}

fn at_home() -> Air {
    Air { around: vec![HOME], known: 1, ..Air::default() }
}

#[test]
fn a_phone_that_is_not_in_the_home_network_still_finds_picco() {
    let mut world = World::new(at_home());
    world.wait(20);
    assert_eq!(world.air.joined.as_deref(), Some(HOME));
    assert_eq!(world.air.noted, [HOME]);
    assert!(world.air.own, "Picco has joined a network without knowing whether the phone is there");
}

#[test]
fn the_codes_lead_to_a_network_that_is_there() {
    let air = Air { meeting_place: HOME.into(), ..at_home() };
    let mut world = World::new(air);
    world.wait(20);
    assert!(!world.air.own);
    world.moment.inviting = true;
    world.wait(1);
    assert!(world.air.own);
    world.wait(600);
    assert!(world.air.own);
    world.moment.inviting = false;
    world.wait(1);
    assert!(!world.air.own);
}

#[test]
fn who_reads_the_codes_finds_picco_at_home_and_in_its_own_network() {
    let mut world = World::new(at_home());
    world.moment.inviting = true;
    world.wait(20);
    assert_eq!(world.air.joined.as_deref(), Some(HOME));
    assert!(world.air.own);

    // Away from home it looks around once, and then it stays where the codes lead.
    let mut world = World::new(Air { known: 1, ..Air::default() });
    world.moment.inviting = true;
    world.wait(20);
    assert!(world.air.own);
    let looked = world.air.looking;
    world.air.around.push(HOME);
    world.wait(600);
    assert_eq!((world.air.looking, world.air.own), (looked, true));
    world.moment.inviting = false;
    world.wait(20);
    assert_eq!(world.air.joined.as_deref(), Some(HOME));
}

#[test]
fn nothing_throws_a_phone_out() {
    let mut world = World::new(Air { known: 1, ..Air::default() });
    world.wait(20);
    world.air.phones = 1;
    world.wait(10);
    // The home network comes into reach, and the app adds another one.
    world.air.around.push(HOME);
    world.air.known = 2;
    world.wait(3600);
    assert_eq!((world.air.disturbed, world.air.own), (0, true));

    // It locks, and is back within a minute.
    world.air.phones = 0;
    world.wait(60);
    assert_eq!(world.air.joined, None);
    world.air.phones = 1;
    world.wait(60);
    assert_eq!((world.air.disturbed, world.air.own), (0, true));

    // It is gone for good. Then Picco looks around, and can still be found.
    world.air.phones = 0;
    world.wait(600);
    assert_eq!(world.air.joined.as_deref(), Some(HOME));
    assert!(world.air.own);
}

#[test]
fn a_phone_that_comes_while_picco_joins_goes_first() {
    let mut world = World::new(Air { refuses: true, ..at_home() });
    world.wait(20);
    assert!(world.air.own);
    while world.air.trying.is_none() {
        world.wait(1);
    }
    world.air.phones = 1;
    world.wait(1);
    assert_eq!(world.air.trying, None);
    world.air.disturbed = 0;
    world.wait(600);
    assert_eq!(world.air.disturbed, 0);
}

#[test]
fn one_network_is_enough_once_the_app_comes_through_it() {
    let mut world = World::new(at_home());
    world.wait(20);
    world.networks.question(true, &mut world.air);
    world.wait(1);
    assert!(world.air.own, "This one came through the network of Picco");
    world.networks.question(false, &mut world.air);
    world.wait(1);
    assert!(!world.air.own);
    assert_eq!(world.air.meeting_place, HOME);

    // It is so after a sleep too, until Picco is somewhere else.
    let mut world = World::new(Air { meeting_place: HOME.into(), ..at_home() });
    world.wait(20);
    assert!(!world.air.own);
    world.air.joined = None;
    world.air.around.clear();
    world.wait(20);
    assert!(world.air.own);
}

#[test]
fn a_book_on_its_way_is_not_disturbed() {
    let mut world = World::new(at_home());
    world.moment.busy = true;
    world.wait(600);
    assert_eq!((world.air.looking, world.air.own), (None, true));
}

#[test]
fn works_when_the_clock_starts_again_from_zero() {
    let mut world = World::new(Air { now: u32::MAX - 5000, ..at_home() });
    for _ in 0..80 {
        world.air.now = world.air.now.wrapping_add(STEP);
        world.networks.update(world.moment, &mut world.air);
        if world.air.trying.take().is_some() {
            world.air.joined = Some(HOME.into());
        }
        // The air counts in its own way.
        if world.air.looking.is_some() {
            world.air.looking = Some(world.air.now.saturating_sub(2001));
        }
    }
    assert_eq!(world.air.joined.as_deref(), Some(HOME));
}
