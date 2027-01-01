//! The apps that did not come with the reader, and the texts that they share with a phone. An app is one file, and what
//! it keeps is in a folder beside it. Nothing here looks into an app: the host knows what one is.

use std::io;

use serde_json::{Value, json};

use crate::Host;
use crate::api::{BAD, CONFLICT, FAILED, Failure, MISSING, fail, held, receive_body, reply_error, reply_json};
use crate::http::{Connection, Request};

/// Each app is `<id>.wasm` here, with its own files in `<id>`.
pub const FOLDER: &str = "/.paperside/apps";
const MOST: u64 = 256 * 1024;
/// In the folder of an app, the names of its texts that were deleted, one in a line. Without it nobody could tell a text
/// that is gone from one that a new card never had.
pub const GONE: &str = ".gone";

/// The same list after this text was written, or deleted.
pub fn gone(list: &[u8], name: &str, is_gone: bool) -> Vec<u8> {
    let list = String::from_utf8_lossy(list);
    let names = list.lines().filter(|other| *other != name).chain(is_gone.then_some(name));
    names.fold(String::new(), |list, name| list + name + "\n").into_bytes()
}

/// What an app says of itself.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Installed {
    pub id: String,
    pub name: String,
    pub version: String,
    /// 32 rows of 32, black where a bit is set.
    pub icon: [u32; 32],
    /// Its files are texts that are written on a phone as well.
    pub has_texts: bool,
}

/// Runs the request if it is about apps.
pub fn answer(request: &Request, connection: &mut Connection, host: &mut dyn Host) -> Option<io::Result<()>> {
    let result = match (request.method.as_str(), request.path.as_str()) {
        ("GET", "/api/apps") => held(None, host, |host| Ok(list(host))),
        ("DELETE", "/api/apps") => remove(request, host),
        ("GET", "/api/texts") => texts(request, host),
        ("GET", "/api/text") => match read_text(request, host) {
            Ok(text) => return Some(connection.reply("200 OK", "text/plain; charset=utf-8", &text, host)),
            Err(failure) => Err(failure),
        },
        ("PUT", "/api/text") => write_text(request, connection, host),
        ("DELETE", "/api/text") => remove_text(request, host),
        _ => return None,
    };
    Some(match result {
        Ok(json) => reply_json(connection, &json, host),
        Err((status, message)) => reply_error(connection, status, &message, host),
    })
}

fn list(host: &mut dyn Host) -> Value {
    let icon = |icon: [u32; 32]| icon.map(|row| format!("{row:032b}").replace('0', ".").replace('1', "#")).to_vec();
    let apps = host.apps().into_iter().map(|Installed { id, name, version, icon: rows, has_texts }| {
        json!({ "id": id, "name": name, "version": version, "icon": icon(rows), "texts": has_texts })
    });
    apps.collect()
}

/// An app that is there, by its id.
fn app(request: &Request, host: &mut dyn Host) -> Result<Installed, Failure> {
    let id = request.query("app").unwrap_or_default();
    host.apps().into_iter().find(|app| app.id == id).ok_or_else(|| (MISSING, "This app is gone".into()))
}

/// What it kept goes with it.
fn remove(request: &Request, host: &mut dyn Host) -> Result<Value, Failure> {
    held(None, host, |host| {
        let id = app(request, host)?.id;
        let folder = format!("{FOLDER}/{id}");
        for name in names(&folder, host) {
            host.remove_file(&format!("{folder}/{name}"));
        }
        let kept = host.find(&folder).is_some() && !host.remove_folder(&folder);
        let removed = host.remove_file(&format!("{FOLDER}/{id}.wasm"));
        host.apps_changed();
        if removed && !kept { Ok(json!({})) } else { fail(FAILED, "The app could not be removed completely") }
    })
}

fn names(folder: &str, host: &mut dyn Host) -> Vec<String> {
    let mut names = Vec::new();
    host.list(folder, &mut |entry| {
        if !entry.folder {
            names.push(entry.name);
        }
        true
    });
    names
}

/// The folder of an app that shares its texts.
fn folder(request: &Request, host: &mut dyn Host) -> Result<(String, String), Failure> {
    let app = app(request, host)?;
    if !app.has_texts {
        return fail(BAD, "This app has no texts");
    }
    Ok((format!("{FOLDER}/{}", app.id), app.id))
}

fn name(request: &Request) -> Result<&str, Failure> {
    let fits = |name: &&str| {
        let wrong = |letter: char| letter.is_control() || r#"/\:*?"<>|"#.contains(letter);
        name.len() <= 100 && name.ends_with(".txt") && !name.starts_with('.') && !name.contains(wrong)
    };
    request.query("name").filter(fits).ok_or_else(|| (BAD, "This name cannot be used".into()))
}

/// Says whether two texts are the same, without sending them. It is FNV-1a.
fn tag(text: &[u8]) -> String {
    let hash = text
        .iter()
        .fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| (hash ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3));
    format!("{hash:016x}")
}

fn read(path: &str, host: &mut dyn Host) -> Option<Vec<u8>> {
    let size = host.find(path).filter(|entry| !entry.folder && entry.size <= MOST)?.size;
    if !host.open(path, 0) {
        return None;
    }
    let mut text = vec![0; size as usize];
    let mut read = 0;
    while read < text.len() {
        match host.read(&mut text[read..]) {
            Some(count @ 1..) => read += count,
            _ => break,
        }
    }
    host.close();
    (read == text.len()).then_some(text)
}

fn texts(request: &Request, host: &mut dyn Host) -> Result<Value, Failure> {
    held(None, host, |host| {
        let (folder, _) = folder(request, host)?;
        let mut names = names(&folder, host);
        names.retain(|name| name.ends_with(".txt") && !name.starts_with('.'));
        names.sort();
        let tags = names.into_iter().filter_map(|name| {
            let tag = tag(&read(&format!("{folder}/{name}"), host)?);
            Some(json!({ "name": name, "tag": tag }))
        });
        let tags: Value = tags.collect();
        let gone = read(&format!("{folder}/{GONE}"), host).unwrap_or_default();
        let gone: Value = String::from_utf8_lossy(&gone).lines().collect();
        Ok(json!({ "texts": tags, "gone": gone }))
    })
}

fn read_text(request: &Request, host: &mut dyn Host) -> Result<Vec<u8>, Failure> {
    let name = name(request)?;
    held(None, host, |host| {
        let (folder, _) = folder(request, host)?;
        read(&format!("{folder}/{name}"), host).ok_or_else(|| (MISSING, "This text is gone".into()))
    })
}

/// A phone says which text it has changed. If the reader has another one by now, both would lose something.
fn check_tag(request: &Request, path: &str, host: &mut dyn Host) -> Result<(), Failure> {
    let there = read(path, host).map(|text| tag(&text)).unwrap_or_default();
    if request.query("tag").unwrap_or_default() == there { Ok(()) } else { fail(CONFLICT, "Picco has another text") }
}

/// All of it, or nothing.
fn write(path: &str, bytes: &[u8], host: &mut dyn Host) -> bool {
    let part = format!("{path}.part");
    // `close` always follows, so that no file stays open.
    let written = host.create(&part, true) && {
        let written = host.write(bytes);
        host.close() && written
    };
    written && host.replace_file(&part, path)
}

fn note_gone(folder: &str, name: &str, is_gone: bool, host: &mut dyn Host) {
    let path = format!("{folder}/{GONE}");
    let before = read(&path, host).unwrap_or_default();
    let after = gone(&before, name, is_gone);
    if after != before {
        write(&path, &after, host);
    }
}

fn write_text(request: &Request, connection: &mut Connection, host: &mut dyn Host) -> Result<Value, Failure> {
    let name = name(request)?;
    let text = receive_body(request, MOST, connection, host)?;
    if str::from_utf8(&text).is_err() {
        return fail(BAD, "This is not a text");
    }
    held(None, host, |host| {
        let (folder, id) = folder(request, host)?;
        let path = format!("{folder}/{name}");
        check_tag(request, &path, host)?;
        let has_folder = host.find(&folder).is_some() || host.create_folder(&folder);
        if !has_folder || !write(&path, &text, host) {
            return fail(FAILED, "The text could not be saved");
        }
        note_gone(&folder, name, false, host);
        host.text_changed(&id, name);
        Ok(json!({ "tag": tag(&text) }))
    })
}

fn remove_text(request: &Request, host: &mut dyn Host) -> Result<Value, Failure> {
    let name = name(request)?;
    held(None, host, |host| {
        let (folder, id) = folder(request, host)?;
        let path = format!("{folder}/{name}");
        if host.find(&path).is_none() {
            return Ok(json!({}));
        }
        check_tag(request, &path, host)?;
        if !host.remove_file(&path) {
            return fail(FAILED, "The text could not be deleted");
        }
        note_gone(&folder, name, true, host);
        host.text_changed(&id, name);
        Ok(json!({}))
    })
}
