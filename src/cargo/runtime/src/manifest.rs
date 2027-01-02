//! What an app says of itself. It is in the file of the app, in a section of its own, so that one file is all there is
//! to an app, and nothing of it has to run to show it on the desktop.

use paperside_ui::app::{App, Badge, Package};
use paperside_ui::canvas::Image;
use serde_json::Value;

const SECTION: &str = "paperside";
const MAGIC: &[u8] = b"\0asm\x01\0\0\0";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Manifest {
    /// Names its file and its folder: small letters, digits and hyphens.
    pub id: String,
    pub name: String,
    pub version: String,
    pub icon: Image,
    /// What it offers in its menu, at most three.
    pub actions: Vec<String>,
    /// Its files are texts, and a phone keeps them as well.
    pub has_texts: bool,
    /// Its icon shows which day it is, as long as Picco knows that.
    pub shows_today: bool,
}

impl Manifest {
    /// Of an app, or nothing if this is none.
    pub fn of(wasm: &[u8]) -> Option<Self> {
        Self::read(&serde_json::from_slice(section(wasm)?).ok()?)
    }

    /// Of an app that came with this version of Picco.
    pub fn of_package(package: &Package, version: &str) -> Option<Self> {
        let mut about: Value = serde_json::from_str(package.about).ok()?;
        about["version"] = version.into();
        about["icon"] = package.icon.lines().collect();
        Self::read(&about)
    }

    /// How it stands on the desktop.
    pub fn app(&self) -> App {
        App {
            id: self.id.clone().into(),
            name: self.name.clone().into(),
            icon: self.icon,
            actions: self.actions.clone(),
            badge: Badge::None,
            today: None,
        }
    }

    fn read(json: &Value) -> Option<Self> {
        let word = |value: &Value, most: usize| {
            let text = value.as_str()?.trim();
            (!text.is_empty() && text.chars().count() <= most && !text.contains(char::is_control)).then(|| text.into())
        };
        let text = |name: &str, most: usize| word(&json[name], most);
        let actions = match &json["actions"] {
            Value::Null => Vec::new(),
            actions => actions.as_array()?.iter().map(|action| word(action, 12)).collect::<Option<Vec<_>>>()?,
        };
        let is = |name: &str| match &json[name] {
            Value::Null => Some(false),
            value => value.as_bool(),
        };
        let manifest = Self {
            id: text("id", 32)?,
            name: text("name", 12)?,
            version: text("version", 16)?,
            icon: picture(&json["icon"])?,
            actions,
            has_texts: is("texts")?,
            shows_today: is("today")?,
        };
        (is_id(&manifest.id) && manifest.actions.len() <= 3).then_some(manifest)
    }
}

pub fn is_id(id: &str) -> bool {
    let fits = |letter: u8| letter.is_ascii_lowercase() || letter.is_ascii_digit() || letter == b'-';
    (1..=32).contains(&id.len()) && id.bytes().all(fits)
}

fn picture(rows: &Value) -> Option<Image> {
    let rows = rows.as_array()?.iter().map(Value::as_str).collect::<Option<Vec<_>>>()?;
    Image::from_rows(rows.into_iter())
}

/// The bytes of our section. Each one is its kind, its length and its content; ours begins with its name.
fn section(wasm: &[u8]) -> Option<&[u8]> {
    let mut rest = wasm.strip_prefix(MAGIC)?;
    while let Some((kind, after)) = rest.split_first() {
        let (length, after) = number(after)?;
        let (content, next) = after.split_at_checked(length)?;
        if *kind == 0 {
            let (length, after) = number(content)?;
            let (name, json) = after.split_at_checked(length)?;
            if name == SECTION.as_bytes() {
                return Some(json);
            }
        }
        rest = next;
    }
    None
}

/// Seven bits in each byte, the lowest first.
fn number(bytes: &[u8]) -> Option<(usize, &[u8])> {
    let mut value = 0;
    for at in 0..5 {
        let byte = *bytes.get(at)?;
        value |= u64::from(byte & 0x7f) << (7 * at);
        if byte & 0x80 == 0 {
            return Some((usize::try_from(value).ok()?, &bytes[at + 1..]));
        }
    }
    None
}
