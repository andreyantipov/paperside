//! Who may talk to this Picco. The code on its screen lets one phone in, once. From then on that phone has a key of its
//! own, and Picco keeps only what it can recognise it by.

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use sha2::{Digest, Sha256};

/// Where the app is. What comes after `#` stays on the phone: a browser sends it to nobody.
const APP: &str = "https://paperside.app/#";
const CODE: &str = "linkCode";
const PHONES: &str = "phones";
/// The one that was not here for the longest time makes room for another.
const MOST_PHONES: usize = 6;
const SIZE: usize = 32;

/// A safe place of the device for a few bytes, and its dice.
pub trait Store {
    /// The certificate of this Picco, which never changes, in DER.
    fn certificate(&mut self) -> Option<Vec<u8>>;
    /// Nothing if it was never written.
    fn read(&mut self, name: &str) -> Vec<u8>;
    fn write(&mut self, name: &str, bytes: &[u8]) -> bool;
    fn random(&mut self, bytes: &mut [u8]);
}

fn mark(text: &str) -> [u8; SIZE] {
    Sha256::digest(text.as_bytes()).into()
}

fn fingerprint(store: &mut dyn Store) -> Option<[u8; SIZE]> {
    Some(Sha256::digest(store.certificate()?).into())
}

fn code(store: &mut dyn Store) -> String {
    let kept = store.read(CODE);
    if !kept.is_empty() {
        return String::from_utf8_lossy(&kept).into_owned();
    }
    // As long as the code on the screen has room for, and far too many to try.
    let mut dice = [0; 9];
    store.random(&mut dice);
    let code = URL_SAFE_NO_PAD.encode(dice);
    store.write(CODE, code.as_bytes());
    code
}

/// What the code on the screen says: where the app is, which Picco this is, and the word that lets a phone in.
pub fn address(store: &mut dyn Store) -> Option<String> {
    let print = URL_SAFE_NO_PAD.encode(fingerprint(store)?);
    Some(format!("{APP}{print}{}", code(store)))
}

/// What a phone looks for in its network. Safari asks there only for names that are made like this, and no other Picco
/// has the same.
pub fn name(store: &mut dyn Store) -> Option<String> {
    let mut id = [0; 16];
    id.copy_from_slice(&fingerprint(store)?[..16]);
    id[6] = id[6] & 0x0F | 0x40;
    id[8] = id[8] & 0x3F | 0x80;
    let hex = id.map(|byte| format!("{byte:02x}")).concat();
    Some([&hex[..8], &hex[8..12], &hex[12..16], &hex[16..20], &hex[20..]].join("-"))
}

/// Whether the phone with this key was let in before.
pub fn is_known(key: &str, store: &mut dyn Store) -> bool {
    let mut phones = store.read(PHONES);
    let Some(at) = phones.as_chunks::<SIZE>().0.iter().position(|phone| *phone == mark(key)) else { return false };
    if at > 0 {
        phones[..(at + 1) * SIZE].rotate_right(SIZE);
        store.write(PHONES, &phones);
    }
    true
}

/// Lets a phone in that has read the code. The next one needs another code.
pub fn admit(word: &str, key: &str, store: &mut dyn Store) -> bool {
    // Compared by their marks, so the time it takes tells nothing about the code.
    if key.len() < 20 || mark(word) != mark(&code(store)) {
        return false;
    }
    let mut phones = mark(key).to_vec();
    phones.extend(store.read(PHONES));
    phones.truncate(MOST_PHONES * SIZE);
    store.write(PHONES, &phones) && store.write(CODE, &[])
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::{MOST_PHONES, Store, address, admit, is_known, name};

    #[derive(Default)]
    struct Flash {
        kept: HashMap<String, Vec<u8>>,
        rolled: u8,
    }

    impl Store for Flash {
        fn certificate(&mut self) -> Option<Vec<u8>> {
            Some(b"Picco".into())
        }
        fn read(&mut self, name: &str) -> Vec<u8> {
            self.kept.get(name).cloned().unwrap_or_default()
        }
        fn write(&mut self, name: &str, bytes: &[u8]) -> bool {
            self.kept.insert(name.into(), bytes.into());
            true
        }
        fn random(&mut self, bytes: &mut [u8]) {
            self.rolled += 1;
            bytes.fill(self.rolled);
        }
    }

    fn word(flash: &mut Flash) -> String {
        let address = address(flash).unwrap();
        address[address.len() - 12..].into()
    }

    #[test]
    fn a_code_lets_one_phone_in() {
        let mut flash = Flash::default();
        let first = word(&mut flash);
        assert_eq!(first, word(&mut flash), "a code stays until somebody has used it");
        let (mine, other) = ("a key of twenty letters", "another key of a phone");
        assert!(!is_known(mine, &mut flash));
        assert!(!admit("wrong", mine, &mut flash) && !admit(&first, "short", &mut flash));
        assert!(admit(&first, mine, &mut flash));
        assert!(is_known(mine, &mut flash) && !is_known(other, &mut flash));
        assert!(!admit(&first, other, &mut flash), "the code was used");
        assert!(!admit("", other, &mut flash), "no code is no way in");
        let next = word(&mut flash);
        assert_ne!(first, next);
        assert!(admit(&next, other, &mut flash));
        assert!(is_known(mine, &mut flash) && is_known(other, &mut flash));
    }

    #[test]
    fn the_phone_that_was_away_longest_makes_room() {
        let mut flash = Flash::default();
        let key = |number: usize| format!("the key of the phone {number}");
        for number in 0..MOST_PHONES {
            let word = word(&mut flash);
            assert!(admit(&word, &key(number), &mut flash));
        }
        // It comes back, so the second one has been away longer.
        assert!(is_known(&key(0), &mut flash));
        let word = word(&mut flash);
        assert!(admit(&word, &key(99), &mut flash));
        assert!(is_known(&key(0), &mut flash) && !is_known(&key(1), &mut flash));
    }

    #[test]
    fn the_address_fits_into_its_code_and_the_name_is_one_that_safari_looks_for() {
        let mut flash = Flash::default();
        // A code of 33 squares takes no more.
        assert_eq!(address(&mut flash).unwrap().len(), 78);
        let name = name(&mut flash).unwrap();
        assert_eq!(name.len(), 36);
        assert_eq!(&name[14..15], "4");
        assert!("89ab".contains(&name[19..20]));
    }
}
