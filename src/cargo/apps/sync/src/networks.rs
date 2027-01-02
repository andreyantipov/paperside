//! Which network Picco is in, so that a phone can reach it. It joins one that it knows, and opens its own as well for as
//! long as the app has not shown that it comes through the other one. What a phone uses is never taken from it.

/// The radio of the device. All of it returns at once.
pub trait Radio {
    /// In milliseconds since the start.
    fn now(&self) -> u32;
    /// The network of somebody else that Picco is in.
    fn joined(&self) -> Option<String>;
    /// How many networks Picco has a password for.
    fn known(&self) -> usize;
    /// Begins to look around. `false` if that is not possible now.
    fn look(&mut self) -> bool;
    /// What it knows of all that it has found, the strongest first. Nothing while it still looks.
    fn found(&mut self) -> Option<Vec<String>>;
    fn join(&mut self, name: &str);
    fn give_up(&mut self);
    /// It has worked.
    fn note_joined(&mut self, name: &str);

    fn open(&mut self) -> bool;
    fn close(&mut self);
    /// How many phones are in its own network.
    fn phones(&self) -> usize;

    /// Where the app came last through a network of somebody else, from the time before the last sleep.
    fn meeting_place(&self) -> String;
    fn set_meeting_place(&mut self, name: &str);
}

/// What happens outside of the radio.
#[derive(Clone, Copy, Debug, Default)]
pub struct Moment {
    /// The codes are on the screen.
    pub inviting: bool,
    /// A book is on its way.
    pub busy: bool,
}

const JOIN_TIME: u32 = 12_000;
const FIRST_PAUSE: u32 = 30_000;
const LONGEST_PAUSE: u32 = 5 * 60_000;
/// A phone that locks leaves the network for a while, and comes back to it.
const PHONE_RETURNS: u32 = 2 * 60_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum State {
    Resting,
    Looking,
    Trying,
    Joined,
}

pub struct Networks {
    state: State,
    /// When it goes on: with looking around, or with the next network.
    next: u32,
    pause: u32,
    found: Vec<String>,
    known: usize,
    own: bool,
    last_phone: Option<u32>,
    meeting_place: String,
}

impl Networks {
    pub fn new(radio: &dyn Radio) -> Self {
        Self {
            state: State::Resting,
            next: radio.now(),
            pause: FIRST_PAUSE,
            found: Vec::new(),
            known: radio.known(),
            own: false,
            last_phone: None,
            meeting_place: radio.meeting_place(),
        }
    }

    /// Whether its own network is there.
    pub fn is_open(&self) -> bool {
        self.own
    }

    /// The app has asked something, through its own network or the one that it has joined.
    pub fn question(&mut self, through_own: bool, radio: &mut dyn Radio) {
        if through_own {
            return;
        }
        if let Some(name) = radio.joined()
            && name != self.meeting_place
        {
            radio.set_meeting_place(&name);
            self.meeting_place = name;
        }
    }

    /// Called a few times in a second.
    pub fn update(&mut self, moment: Moment, radio: &mut dyn Radio) {
        let now = radio.now();
        if self.own && radio.phones() > 0 {
            self.last_phone = Some(now);
        }
        // The radio is on one channel only: to look for another network is to leave the phone.
        let phone_stays = self.last_phone.is_some_and(|last| now.wrapping_sub(last) < PHONE_RETURNS);
        // To open its own network while it looks around would spoil both. So whoever reads the codes at home finds Picco
        // in the network of the house, and only after that in its own, which then stays as long as the codes do.
        let keeps = self.own && (moment.inviting || phone_stays);
        if radio.known() != self.known {
            self.known = radio.known();
            if self.state == State::Resting {
                self.next = now;
            }
        }
        self.join(!keeps && !moment.busy, radio);

        // That Picco has joined a network does not mean that the phone is in it.
        let meets = radio.joined().is_some_and(|name| name == self.meeting_place);
        let alone = self.state == State::Resting;
        let joined = self.state == State::Joined;
        if !self.own && (alone || (joined && (moment.inviting || !meets))) {
            self.own = radio.open();
        } else if self.own && joined && meets && !keeps {
            radio.close();
            self.own = false;
        }
    }

    fn join(&mut self, may_look: bool, radio: &mut dyn Radio) {
        let now = radio.now();
        let is_due = now.wrapping_sub(self.next).cast_signed() >= 0;
        if let Some(name) = radio.joined() {
            if self.state != State::Joined {
                radio.note_joined(&name);
            }
            self.state = State::Joined;
            self.pause = FIRST_PAUSE;
            return;
        }
        match self.state {
            State::Joined => self.rest(0, now),
            State::Resting if !is_due || !may_look => {}
            State::Resting => {
                if self.known == 0 || !radio.look() {
                    return self.rest(self.pause, now);
                }
                self.state = State::Looking;
            }
            State::Looking => {
                let Some(found) = radio.found() else { return };
                self.found = found;
                self.next_network(may_look, radio);
            }
            State::Trying if may_look && !is_due => {}
            State::Trying => {
                radio.give_up();
                self.next_network(may_look, radio);
            }
        }
    }

    fn next_network(&mut self, may_look: bool, radio: &mut dyn Radio) {
        let now = radio.now();
        if !may_look {
            return self.rest(FIRST_PAUSE, now);
        }
        if self.found.is_empty() {
            self.rest(self.pause, now);
            self.pause = (self.pause * 2).min(LONGEST_PAUSE);
            return;
        }
        radio.join(&self.found.remove(0));
        self.state = State::Trying;
        self.next = now.wrapping_add(JOIN_TIME);
    }

    fn rest(&mut self, time: u32, now: u32) {
        self.state = State::Resting;
        self.next = now.wrapping_add(time);
    }
}
