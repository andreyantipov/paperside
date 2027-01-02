//! How a phone reaches Picco: directly, with WebRTC and nothing but a data channel. The app knows from the code on the
//! screen which certificate this Picco has, so nobody else can take its place, and no server has to bring them together.
//!
//! On the channel texts arrange things, and bytes are what a question and its answer are made of:
//!
//! | The phone            | Picco                                                                      |
//! | -------------------- | -------------------------------------------------------------------------- |
//! | `hello <code> <key>` | `welcome` if it knows the key or the code, `stranger` if it knows neither  |
//! | `ask`                | Bytes of the question follow. Then come those of the answer.               |
//! |                      | `took <count>`: so many bytes of the question are used, and more may come. |
//! | `stop`               | The phone no longer wants the answer.                                      |
//! |                      | `end` after all of an answer, `lost` if that is not all of it.             |

mod gate;
pub mod keys;
mod phone;
mod stun;

use std::collections::VecDeque;
use std::io::{self, ErrorKind, Read, Write};
use std::net::{IpAddr, Ipv4Addr, SocketAddr, UdpSocket};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, SyncSender, sync_channel};
use std::thread;
use std::time::{Duration, Instant};

pub use gate::Gate;
pub use keys::Store;
pub use phone::{Gone, Out, Tunnel};
use phone::{Message, Phone};

pub const PORT: u16 = 41234;

/// What a packet can have at most in any network.
const PACKET: usize = 1500;
/// The system keeps only six for us, so they are taken out at once, also while Picco writes to its card.
const MOST_PACKETS: usize = 96;
const THREAD: usize = 4 * 1024;
/// A new one, for instance the same phone after it slept, makes the one leave that is silent longest.
const MOST_PHONES: usize = 3;
/// A browser asks every few seconds whether we are still here.
const SILENCE: Duration = Duration::from_secs(20);
/// How long one try to read or to write takes.
const STEP: Duration = Duration::from_millis(250);
/// The app sends no more than it is told that we took, and a little ahead.
const AHEAD: usize = 64 * 1024;
const TELL_EVERY: usize = 8 * 1024;
const BLOCK: usize = 8 * 1024;

/// What Picco brings to it.
pub trait Porter: Store {
    /// The encryption for one more phone, with the certificate of this Picco.
    fn tunnel(&mut self) -> Option<Box<dyn Tunnel>>;
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Asks {
    Nothing,
    Something,
    /// It did, and has changed its mind.
    Stopped,
}

struct Guest {
    phone: Phone,
    seen: Instant,
    is_known: bool,
    asks: Asks,
    /// Of its question.
    inbox: VecDeque<u8>,
    taken: usize,
    told: usize,
    /// Words that wait for somebody who can look up its key.
    words: Vec<String>,
    gone: bool,
}

impl Guest {
    fn hear(&mut self, message: Message) {
        match message {
            Message::Text(text) => match text.as_str() {
                "ask" if self.is_known && self.asks == Asks::Nothing => {
                    self.inbox.clear();
                    (self.taken, self.told) = (0, 0);
                    self.asks = Asks::Something;
                }
                "stop" if self.asks == Asks::Something => self.asks = Asks::Stopped,
                _ if self.words.len() < 4 => self.words.push(text),
                _ => self.gone = true,
            },
            Message::Bytes(bytes) if self.asks == Asks::Something => {
                self.gone |= self.inbox.len() + bytes.len() > 2 * AHEAD;
                self.inbox.extend(bytes);
            }
            // What comes after an answer that did not wait for all of the question.
            Message::Bytes(_) => {}
        }
    }

    fn greet(&mut self, store: &mut dyn Store) {
        for text in std::mem::take(&mut self.words) {
            let words: Vec<_> = text.split(' ').collect();
            self.is_known = match words[..] {
                // A phone goes on to say the code that it has used once.
                ["hello", code, key] => keys::is_known(key, store) || keys::admit(code, key, store),
                _ => continue,
            };
            self.phone.say(if self.is_known { b"welcome" } else { b"stranger" }, true);
        }
    }

    fn turn(&mut self, now: Instant, socket: &UdpSocket) -> Option<Instant> {
        let at = self.phone.at;
        let mut heard = Vec::new();
        let next = self.phone.turn(now, &mut |packet| post(socket, packet, at), &mut |message| heard.push(message));
        heard.into_iter().for_each(|message| self.hear(message));
        self.gone |= next.is_err() || now.saturating_duration_since(self.seen) > SILENCE;
        next.ok().flatten()
    }
}

/// The radio takes a few packets at once, and is soon ready for more.
fn post(socket: &UdpSocket, packet: &[u8], to: SocketAddr) {
    for _ in 0..50 {
        match socket.send_to(packet, to) {
            Err(error) if error.kind() == ErrorKind::WouldBlock || error.raw_os_error() == Some(NO_ROOM) => {
                thread::sleep(Duration::from_millis(1));
            }
            // What is lost for another reason is sent again, or the phone is gone.
            _ => return,
        }
    }
}
/// `ENOMEM`, the same on Picco and on a computer.
const NO_ROOM: i32 = 12;

/// With this byte DTLS begins when the two do not know each other yet.
const GREETING: u8 = 22;

type Packet = (SocketAddr, Vec<u8>);

fn receive(socket: &UdpSocket, packets: &SyncSender<Packet>, closed: &AtomicBool) {
    let mut buffer = vec![0; PACKET];
    while !closed.load(Ordering::Relaxed) {
        if let Ok((size, from)) = socket.recv_from(&mut buffer) {
            // One that does not fit is lost, as it can be on any way.
            let _ = packets.try_send((from, buffer[..size].into()));
        }
    }
}

pub struct Link {
    socket: Arc<UdpSocket>,
    packets: Receiver<Packet>,
    closed: Arc<AtomicBool>,
    receiver: Option<thread::JoinHandle<()>>,
    guests: Vec<Guest>,
}

impl Link {
    pub fn bind(address: impl std::net::ToSocketAddrs) -> io::Result<Self> {
        let socket = Arc::new(UdpSocket::bind(address)?);
        socket.set_read_timeout(Some(STEP))?;
        let closed = Arc::new(AtomicBool::new(false));
        let (sender, packets) = sync_channel(MOST_PACKETS);
        let (its_socket, its_closed) = (socket.clone(), closed.clone());
        let receiver =
            thread::Builder::new().stack_size(THREAD).spawn(move || receive(&its_socket, &sender, &its_closed))?;
        Ok(Self { socket, packets, closed, receiver: Some(receiver), guests: Vec::new() })
    }

    /// Waits so long at most for a phone that asks something.
    pub fn listen(&mut self, wait: Duration, porter: &mut dyn Porter) -> Option<Talk<'_>> {
        let until = Instant::now() + wait;
        loop {
            for guest in &mut self.guests {
                guest.greet(porter);
            }
            if let Some(at) = self.guests.iter().position(|guest| guest.asks != Asks::Nothing) {
                // The others come first the next time.
                let guest = self.guests.remove(at);
                self.guests.push(guest);
                return Some(Talk { link: self });
            }
            let now = Instant::now();
            if now >= until {
                return None;
            }
            self.pump(until - now, Some(porter));
        }
    }

    /// Passes on what comes and goes. While a phone is answered no other one is let in.
    fn pump(&mut self, wait: Duration, mut porter: Option<&mut dyn Porter>) {
        let now = Instant::now();
        let mut next = now + wait;
        for guest in &mut self.guests {
            next = guest.turn(now, &self.socket).map_or(next, |at| next.min(at));
        }
        self.guests.retain(|guest| !guest.gone);
        let first = self.packets.recv_timeout(next.saturating_duration_since(now));
        let packets: Vec<_> = first.into_iter().chain(self.packets.try_iter()).collect();
        let came = !packets.is_empty();
        for (from, packet) in packets {
            let now = Instant::now();
            let known = self.guests.iter().position(|guest| guest.phone.at == from);
            if known.is_none() && stun::is_question(&packet) {
                if let Some(answer) = stun::answer(&packet, from) {
                    post(&self.socket, &answer, from);
                }
                continue;
            }
            let admitted = match (known, &mut porter) {
                (None, Some(porter)) if packet.first() == Some(&GREETING) => self.admit(from, now, &mut **porter),
                _ => known,
            };
            let Some(at) = admitted else { continue };
            let Self { socket, guests, .. } = self;
            let guest = &mut guests[at];
            guest.seen = now;
            guest.gone |= guest.phone.take(&packet, now, &mut |out| post(socket, out, from)).is_err();
        }
        if came {
            let now = Instant::now();
            for guest in &mut self.guests {
                guest.turn(now, &self.socket);
            }
        }
    }

    fn admit(&mut self, from: SocketAddr, now: Instant, porter: &mut dyn Porter) -> Option<usize> {
        if self.guests.len() == MOST_PHONES {
            let silent = (0..MOST_PHONES).min_by_key(|at| self.guests[*at].seen)?;
            self.guests.remove(silent);
        }
        self.guests.push(Guest {
            phone: Phone::new(from, porter.tunnel()?),
            seen: now,
            is_known: false,
            asks: Asks::Nothing,
            inbox: VecDeque::new(),
            taken: 0,
            told: 0,
            words: Vec::new(),
            gone: false,
        });
        Some(self.guests.len() - 1)
    }
}

impl Drop for Link {
    fn drop(&mut self) {
        self.closed.store(true, Ordering::Relaxed);
        if let Some(receiver) = self.receiver.take() {
            let _ = receiver.join();
        }
    }
}

/// One question of a phone and its answer. After a timeout the same `read` or `write` can be tried again.
pub struct Talk<'a> {
    /// The last of its guests is the one that asks.
    link: &'a mut Link,
}

impl Talk<'_> {
    /// This was all of the answer. Without it the phone hears that something is missing.
    pub fn end(mut self) {
        self.close(b"end");
    }

    fn close(&mut self, last: &[u8]) {
        if let Some(guest) = self.link.guests.last_mut().filter(|guest| guest.asks != Asks::Nothing) {
            guest.asks = Asks::Nothing;
            guest.inbox.clear();
            guest.phone.say(last, true);
        }
    }

    pub fn peer(&self) -> Ipv4Addr {
        match self.link.guests.last().map(|guest| guest.phone.at.ip()) {
            Some(IpAddr::V4(address)) => address,
            _ => Ipv4Addr::UNSPECIFIED,
        }
    }

    fn guest(&mut self) -> io::Result<&mut Guest> {
        // It was the last one, so without it another one would be there, and that one asks nothing of us.
        match self.link.guests.last_mut() {
            Some(guest) if !guest.gone && guest.asks == Asks::Something => Ok(guest),
            _ => Err(ErrorKind::ConnectionAborted.into()),
        }
    }

    /// Tries until something can be done, but not for long.
    fn attempt<T>(&mut self, mut work: impl FnMut(&mut Guest) -> Option<T>) -> io::Result<T> {
        let until = Instant::now() + STEP;
        loop {
            if let Some(done) = work(self.guest()?) {
                return Ok(done);
            }
            let left = until.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return Err(ErrorKind::WouldBlock.into());
            }
            self.link.pump(left, None);
        }
    }
}

impl Read for Talk<'_> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        self.attempt(|guest| {
            let count = guest.inbox.read(buffer).unwrap_or(0);
            guest.taken += count;
            if guest.taken - guest.told >= TELL_EVERY {
                guest.told = guest.taken;
                guest.phone.say(format!("took {}", guest.taken).as_bytes(), true);
            }
            (count > 0).then_some(count)
        })
    }
}

impl Write for Talk<'_> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let part = &bytes[..bytes.len().min(BLOCK)];
        let count =
            self.attempt(|guest| (guest.phone.is_ready() && guest.phone.say(part, false)).then_some(part.len()))?;
        // It goes out at once, and is no longer in the way of the next part.
        self.link.pump(Duration::ZERO, None);
        Ok(count)
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl Drop for Talk<'_> {
    fn drop(&mut self) {
        self.close(b"lost");
    }
}
