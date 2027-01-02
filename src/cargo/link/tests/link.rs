//! A phone made of the same libraries talks to Picco over real packets.

mod support;

use std::io::{Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpStream, UdpSocket};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};
use std::{env, fs, process};

use dimpl::certificate::generate_self_signed_certificate;
use hmac::{Hmac, KeyInit, Mac};
use paperside_link::{Gate, Link, Tunnel, keys};
use sctp_proto::{
    Association, AssociationHandle, ClientConfig, DatagramEvent, Endpoint, EndpointConfig, Event, Payload,
    PayloadProtocolIdentifier as Kind, StreamEvent,
};
use sha1::Sha1;
use support::{Computer, Encryption};

/// Answers with what it was asked, twice, and keeps to itself what it is told so.
struct Picco {
    at: SocketAddr,
    keys: PathBuf,
    running: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Picco {
    fn start() -> Self {
        static COUNT: AtomicU32 = AtomicU32::new(0);
        let id = COUNT.fetch_add(1, Ordering::Relaxed);
        let keys = env::temp_dir().join(format!("paperside-link-{}-{id}", process::id()));
        let port = UdpSocket::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
        let at = SocketAddr::from(([127, 0, 0, 1], port));
        let running = Arc::new(AtomicBool::new(true));
        let mut computer = Computer::new(&keys).unwrap();
        let thread = thread::spawn({
            let running = running.clone();
            move || {
                let mut link = Link::bind(at).unwrap();
                while running.load(Ordering::Relaxed) {
                    let Some(mut talk) = link.listen(Duration::from_millis(20), &mut computer) else { continue };
                    assert_eq!(talk.peer(), Ipv4Addr::LOCALHOST);
                    if echo(&mut talk).is_ok() {
                        talk.end();
                    }
                }
            }
        });
        Self { at, keys, running, thread: Some(thread) }
    }

    fn code(&self) -> String {
        let address = keys::address(&mut Computer::new(&self.keys).unwrap()).unwrap();
        address[address.len() - 12..].into()
    }
}

impl Drop for Picco {
    fn drop(&mut self) {
        self.running.store(false, Ordering::Relaxed);
        let end = self.thread.take().unwrap().join();
        let _ = fs::remove_dir_all(&self.keys);
        assert!(end.is_ok() || thread::panicking());
    }
}

fn is_pause(error: &std::io::Error) -> bool {
    error.kind() == std::io::ErrorKind::WouldBlock
}

/// The first four bytes say how many follow.
fn echo(talk: &mut (impl Read + Write)) -> std::io::Result<()> {
    let mut asked = Vec::new();
    let mut part = [0; 5000];
    while asked.len() < 4 || asked.len() < 4 + u32::from_be_bytes(asked[..4].try_into().unwrap()) as usize {
        match talk.read(&mut part) {
            Err(error) if is_pause(&error) => {}
            count => asked.extend(&part[..count?]),
        }
    }
    for _ in 0..2 {
        let mut left = &asked[4..];
        while !left.is_empty() {
            match talk.write(left) {
                Err(error) if is_pause(&error) => {}
                count => left = &left[count?..],
            }
        }
    }
    Ok(())
}

struct Phone {
    socket: UdpSocket,
    picco: SocketAddr,
    tunnel: Encryption,
    endpoint: Endpoint,
    handle: AssociationHandle,
    association: Association,
    texts: Vec<String>,
    bytes: Vec<u8>,
    /// Each of so many packets is lost, on both ways.
    loses: Option<usize>,
    passed: usize,
}

impl Phone {
    fn new(picco: &Picco, loses: Option<usize>) -> Self {
        let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
        socket.set_read_timeout(Some(Duration::from_millis(2))).unwrap();
        let mut endpoint = Endpoint::new(Arc::new(EndpointConfig::default()), None);
        let (handle, association) = endpoint.connect(Instant::now(), ClientConfig::default(), picco.at).unwrap();
        let tunnel = Encryption::new(generate_self_signed_certificate().unwrap(), true);
        Self {
            socket,
            picco: picco.at,
            tunnel,
            endpoint,
            handle,
            association,
            texts: Vec::new(),
            bytes: Vec::new(),
            loses,
            passed: 0,
        }
    }

    /// As a browser begins: it asks whether somebody is there, and signs that with what both know.
    fn knock(&self) -> bool {
        let name = b"paperside/0123456789abcdefghijkl:phone";
        let mut question = vec![0, 1, 0, 0, 0x21, 0x12, 0xA4, 0x42];
        question.extend([7; 12]);
        question.extend([0, 6, 0, name.len() as u8]);
        question.extend(name);
        question.resize(question.len().next_multiple_of(4), 0);
        question[3] = (question.len() - 20) as u8;
        let mut answer = [0; 200];
        let until = Instant::now() + Duration::from_secs(5);
        while Instant::now() < until {
            self.socket.send_to(&question, self.picco).unwrap();
            let Ok((size, _)) = self.socket.recv_from(&mut answer) else { continue };
            assert_eq!(&answer[..2], [1, 1]);
            assert_eq!(&answer[4..20], &question[4..20]);
            // The signature is the last but one, 24 bytes long, and after it come 8 of a checksum.
            let signed = size - 32;
            let mut head = answer[..signed].to_vec();
            head[2..4].copy_from_slice(&((signed - 20 + 24) as u16).to_be_bytes());
            let mut right = Hmac::<Sha1>::new_from_slice(b"paperside/0123456789abcdefghijkl").unwrap();
            right.update(&head);
            return right.verify_slice(&answer[signed + 4..signed + 24]).is_ok();
        }
        false
    }

    fn turn(&mut self) {
        let Self { socket, picco, tunnel, endpoint, handle, association, loses, passed, .. } = self;
        let mut is_lost = || {
            *passed += 1;
            loses.is_some_and(|each| *passed % each == 0)
        };
        let mut out = Vec::new();
        let mut buffer = [0; 2048];
        let (mut packets, now) = (vec![None], Instant::now());
        if let Ok((size, _)) = socket.recv_from(&mut buffer)
            && !is_lost()
        {
            packets.push(Some(&buffer[..size]));
        }
        for packet in packets {
            let heard = tunnel.take(packet, now, &mut |packet| out.push(packet.to_vec()), &mut |data| {
                if let Some((_, DatagramEvent::AssociationEvent(event))) =
                    endpoint.handle(now, *picco, None, None, data.to_vec().into())
                {
                    association.handle_event(event);
                }
            });
            heard.unwrap();
        }
        association.handle_timeout(now);
        while let Some(event) = association.poll_endpoint_event() {
            if let Some(event) = endpoint.handle_event(*handle, event) {
                association.handle_event(event);
            }
        }
        while let Some(event) = association.poll() {
            match event {
                Event::Connected => drop(association.open_stream(0, Kind::Binary).unwrap()),
                Event::Stream(StreamEvent::Readable { id }) => {
                    while let Ok(Some(chunks)) = association.stream(id).and_then(|mut stream| stream.read_sctp()) {
                        let mut bytes = vec![0; chunks.len()];
                        chunks.read(&mut bytes).unwrap();
                        match chunks.ppi {
                            Kind::String => self.texts.push(String::from_utf8(bytes).unwrap()),
                            _ => self.bytes.extend(bytes),
                        }
                    }
                }
                _ => {}
            }
        }
        while let Some(transmit) = association.poll_transmit(now) {
            let Payload::RawEncode(parts) = transmit.payload else { continue };
            for part in parts {
                // Before the two agree on the encryption it cannot go out, and comes again.
                let _ = tunnel.write(&part, &mut |packet| out.push(packet.to_vec()));
            }
        }
        for packet in out.iter().filter(|_| !is_lost()) {
            socket.send_to(packet, *picco).unwrap();
        }
    }

    fn until(&mut self, what: &str, mut done: impl FnMut(&mut Self) -> bool) {
        let until = Instant::now() + Duration::from_secs(8);
        while !done(self) {
            assert!(Instant::now() < until, "{what}: {:?}, {} bytes", self.texts, self.bytes.len());
            self.turn();
        }
    }

    fn say(&mut self, message: &[u8], kind: Kind) {
        self.until("the channel opens", |phone| phone.association.stream(0).is_ok());
        self.association.stream(0).unwrap().write_with_ppi(message, kind).unwrap();
    }

    fn hears(&mut self, text: &str) {
        self.until(text, |phone| !phone.texts.is_empty());
        assert_eq!(self.texts.remove(0), text);
    }

    fn arrives(&mut self, hello: &str) {
        assert!(self.knock(), "Picco does not prove that it knows the phone");
        self.say(hello.as_bytes(), Kind::String);
    }

    /// Asks with so many bytes, and gets twice as many.
    fn ask(&mut self, size: u32) {
        let asked: Vec<u8> = (0..size).map(|n| (n % 251) as u8).collect();
        self.say(b"ask", Kind::String);
        self.say(&size.to_be_bytes(), Kind::Binary);
        for part in asked.chunks(16 * 1024) {
            self.say(part, Kind::Binary);
        }
        self.until("the answer ends", |phone| phone.texts.iter().any(|text| text == "end"));
        self.texts.clear();
        assert!(std::mem::take(&mut self.bytes) == asked.repeat(2), "other bytes came");
    }
}

const MINE: &str = "a-key-that-only-this-phone-has";

#[test]
fn a_phone_with_the_code_may_ask() {
    let picco = Picco::start();
    let code = picco.code();
    let mut phone = Phone::new(&picco, None);
    phone.arrives(&format!("hello no-code {MINE}"));
    phone.hears("stranger");
    // Without a word of welcome it is not heard.
    phone.say(b"ask", Kind::String);
    phone.say(&4_u32.to_be_bytes(), Kind::Binary);
    phone.say(format!("hello {code} {MINE}").as_bytes(), Kind::String);
    phone.hears("welcome");
    assert!(phone.bytes.is_empty());
    for size in [1, 100, 60_000] {
        phone.ask(size);
    }

    // The next day it has only its key, and another phone cannot use the code again.
    let mut later = Phone::new(&picco, None);
    later.arrives(&format!("hello {code} {MINE}"));
    later.hears("welcome");
    later.ask(10);
    let mut other = Phone::new(&picco, None);
    other.arrives(&format!("hello {code} another-key-of-a-phone"));
    other.hears("stranger");
    // The first one is still here.
    phone.ask(10);
}

#[test]
fn nothing_is_lost_on_a_bad_way() {
    let picco = Picco::start();
    let mut phone = Phone::new(&picco, Some(9));
    phone.arrives(&format!("hello {} {}", picco.code(), MINE));
    phone.hears("welcome");
    phone.ask(50_000);
}

#[test]
fn a_phone_can_change_its_mind() {
    let picco = Picco::start();
    let mut phone = Phone::new(&picco, None);
    phone.arrives(&format!("hello {} {}", picco.code(), MINE));
    phone.hears("welcome");
    phone.say(b"ask", Kind::String);
    phone.say(&1_000_000_u32.to_be_bytes(), Kind::Binary);
    phone.say(b"stop", Kind::String);
    phone.hears("lost");
    // What was on its way belongs to nothing.
    phone.say(&[1; 3000], Kind::Binary);
    phone.ask(500);
}

#[test]
fn others_come_in_while_some_are_silent() {
    let picco = Picco::start();
    let mut phones: Vec<_> = (0..5).map(|_| Phone::new(&picco, None)).collect();
    for phone in &mut phones {
        phone.arrives(&format!("hello {} {MINE}", picco.code()));
        phone.hears("welcome");
    }
    phones[4].ask(1000);
}

#[test]
fn an_iphone_stays_in_the_network_of_picco() {
    let gate = Gate::bind("127.0.0.1:0").unwrap();
    for (path, status) in [("/hotspot-detect.html", "200 OK"), ("/", "404 Not Found")] {
        let mut stream = TcpStream::connect(("127.0.0.1", gate.port().unwrap())).unwrap();
        stream.write_all(format!("GET {path} HTTP/1.1\r\nHost: captive.apple.com\r\n\r\n").as_bytes()).unwrap();
        gate.poll();
        let mut reply = String::new();
        stream.read_to_string(&mut reply).unwrap();
        assert!(reply.starts_with(&format!("HTTP/1.1 {status}")), "{reply}");
        assert_eq!(reply.contains("<TITLE>Success</TITLE>"), status == "200 OK");
    }
}
