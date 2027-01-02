//! Answers the question of a browser whether it reaches us. That is all an "ICE lite" side has to do.
use std::net::{IpAddr, SocketAddr};

use hmac::{Hmac, KeyInit, Mac};
use sha1::Sha1;

const COOKIE: [u8; 4] = [0x21, 0x12, 0xA4, 0x42];
const HEAD: usize = 20;
const USERNAME: u16 = 0x0006;
const INTEGRITY: u16 = 0x0008;
const ADDRESS: u16 = 0x0020;
const FINGERPRINT: u16 = 0x8028;

fn crc32(bytes: &[u8]) -> u32 {
    !bytes.iter().fold(!0_u32, |crc, byte| {
        (0..8).fold(crc ^ u32::from(*byte), |crc, _| (crc >> 1) ^ (0xEDB8_8320 & (crc & 1).wrapping_neg()))
    })
}

fn find(packet: &[u8], wanted: u16) -> Option<&[u8]> {
    let mut at = HEAD;
    while let Some(head) = packet.get(at..at + 4) {
        let (kind, size) =
            (u16::from_be_bytes([head[0], head[1]]), usize::from(u16::from_be_bytes([head[2], head[3]])));
        let value = packet.get(at + 4..at + 4 + size)?;
        if kind == wanted {
            return Some(value);
        }
        at += 4 + size.next_multiple_of(4);
    }
    None
}

fn add(packet: &mut Vec<u8>, kind: u16, value: &[u8]) {
    packet.extend(kind.to_be_bytes());
    packet.extend((value.len() as u16).to_be_bytes());
    packet.extend(value);
}

/// The length in the head counts what is signed next, before it is there.
fn expect(packet: &mut [u8], more: usize) {
    let length = (packet.len() - HEAD + more) as u16;
    packet[2..4].copy_from_slice(&length.to_be_bytes());
}

pub fn is_question(packet: &[u8]) -> bool {
    packet.len() >= HEAD && packet[..2] == [0, 1] && packet[4..8] == COOKIE
}

/// The name that the phone gives us is our password as well: it has made both up.
pub fn answer(question: &[u8], from: SocketAddr) -> Option<Vec<u8>> {
    let name = std::str::from_utf8(find(question, USERNAME)?).ok()?;
    let (ours, _) = name.split_once(':')?;
    let mut out = vec![1, 1, 0, 0];
    out.extend(&question[4..HEAD]);
    let IpAddr::V4(ip) = from.ip() else { return None };
    let mut address = vec![0, 1];
    address.extend((from.port() ^ 0x2112).to_be_bytes());
    address.extend(ip.octets().iter().zip(COOKIE).map(|(byte, mask)| byte ^ mask));
    add(&mut out, ADDRESS, &address);
    expect(&mut out, 24);
    let mut signature = Hmac::<Sha1>::new_from_slice(ours.as_bytes()).ok()?;
    signature.update(&out);
    add(&mut out, INTEGRITY, &signature.finalize().into_bytes());
    expect(&mut out, 8);
    let sum = crc32(&out) ^ 0x5354_554E;
    add(&mut out, FINGERPRINT, &sum.to_be_bytes());
    Some(out)
}
