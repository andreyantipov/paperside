//! Where the reading of a book stopped. CrossPoint keeps it in `progress.bin`, beside what it made from the book:
//! the chapter, the page and the number of pages in 16 bits each, and in 32 bits how many characters of the
//! chapter come before the page. Only the last one means the same on an iPhone.

use serde_json::{Value as Json, json};

use crate::Host;

/// The page is only a guess here, for the percentage on the home screen.
const PAGES: u16 = 1000;
const LONGEST: usize = 10;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    /// One more than the last chapter stands for a finished book.
    pub chapter: u16,
    /// Missing if the reader had not laid out the chapter yet.
    pub offset: Option<u32>,
    /// How much of the chapter is read, from 0 to 1.
    pub part: f64,
}

impl Place {
    pub fn from_json(json: &[u8]) -> Option<Self> {
        let json: Json = serde_json::from_slice(json).ok()?;
        Some(Self {
            chapter: json["chapter"].as_u64()?.try_into().ok()?,
            offset: Some(json["offset"].as_u64()?.try_into().ok()?),
            part: json["part"].as_f64().filter(|part| (0.0..=1.0).contains(part))?,
        })
    }

    pub fn to_json(self) -> Json {
        json!({ "chapter": self.chapter, "offset": self.offset, "part": self.part })
    }

    fn from_bytes(bytes: &[u8]) -> Option<Self> {
        let short = |at: usize| Some(u16::from_le_bytes(bytes.get(at..at + 2)?.try_into().ok()?));
        let (chapter, page, pages) = (short(0)?, short(2)?, short(4).unwrap_or(0));
        let offset = bytes.get(6..10).and_then(|offset| Some(u32::from_le_bytes(offset.try_into().ok()?)));
        // A page that is not known yet is written as the largest number.
        let part = if page < pages { f64::from(page) / f64::from(pages) } else { 0.0 };
        Some(Self { chapter, offset, part })
    }

    fn to_bytes(self) -> Vec<u8> {
        let page = ((self.part * f64::from(PAGES)) as u16).min(PAGES - 1);
        let mut bytes = [self.chapter, page, PAGES].map(u16::to_le_bytes).concat();
        bytes.extend(self.offset.map(u32::to_le_bytes).into_iter().flatten());
        bytes
    }
}

pub fn read(book: &str, host: &mut dyn Host) -> Option<Place> {
    let file = format!("{}/progress.bin", host.cache_of(book)?);
    host.find(&file)?;
    if !host.open(&file) {
        return None;
    }
    let mut bytes = [0; LONGEST];
    let count = host.read(&mut bytes);
    host.close();
    Place::from_bytes(&bytes[..count?])
}

pub fn write(book: &str, place: Place, host: &mut dyn Host) -> bool {
    let Some(cache) = host.cache_of(book) else { return false };
    if host.find(&cache).is_none() && !host.create_folder(&cache) {
        return false;
    }
    // With its pages ready the reader would go by the number of the page. Without them it makes
    // them again when the book is opened, and looks for the characters.
    let pages = format!("{cache}/sections/{}.bin", place.chapter);
    if host.find(&pages).is_some() && !host.remove_file(&pages) {
        return false;
    }
    let (file, part) = (format!("{cache}/progress.bin"), format!("{cache}/progress.bin.tmp"));
    if !host.create(&part) {
        return false;
    }
    let written = host.write(&place.to_bytes());
    host.close() && written && host.replace_file(&part, &file)
}
