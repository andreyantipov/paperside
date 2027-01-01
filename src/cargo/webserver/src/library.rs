//! Everything on the card in one answer, so that the iPhone can show the same without the reader.

use std::hash::{BuildHasher, Hasher, RandomState};
use std::io;

use serde_json::json;

use crate::http::{Chunks, Connection};
use crate::{Entry, Host, place};

const FOLDER: &str = "/.paperside";
const NAME: &str = "/.paperside/card";
const LENGTH: usize = 16;

/// Tells one card from another: what is missing on a new card was not deleted by anybody.
pub fn card(host: &mut dyn Host) -> Option<String> {
    if let Some(name) = read_name(host) {
        return Some(name);
    }
    if host.find(FOLDER).is_none() && !host.create_folder(FOLDER) {
        return None;
    }
    let name = format!("{:0LENGTH$x}", RandomState::new().build_hasher().finish());
    let written = host.create(NAME, true) && host.write(name.as_bytes());
    (host.close() && written).then_some(name)
}

fn read_name(host: &mut dyn Host) -> Option<String> {
    if host.find(NAME)?.size != LENGTH as u64 || !host.open(NAME, 0) {
        return None;
    }
    let mut bytes = [0; LENGTH];
    let count = host.read(&mut bytes);
    host.close();
    let name = std::str::from_utf8(&bytes).ok()?;
    (count == Some(LENGTH) && name.bytes().all(|byte| byte.is_ascii_hexdigit())).then(|| name.into())
}

/// One folder is in memory at a time. If one cannot be read, the answer breaks off: half a list would look as if
/// the other half was deleted.
pub fn send(card: &str, connection: &mut Connection, host: &mut dyn Host) -> io::Result<()> {
    let headers = "Content-Type: application/json\r\nTransfer-Encoding: chunked\r\nCache-Control: no-store\r\n";
    connection.head("200 OK", headers, host)?;
    let mut reply = Chunks::new();
    reply.write(format!("{{\"card\":\"{card}\",\"entries\":[").as_bytes(), connection, host);
    let mut separator = "";
    let mut left = vec![String::new()];
    let mut complete = true;
    while let Some(folder) = left.pop() {
        let mut entries = Vec::new();
        complete = host.list(if folder.is_empty() { "/" } else { &folder }, &mut |entry| {
            if !entry.hidden {
                entries.push(entry);
            }
            true
        });
        if !complete {
            break;
        }
        for Entry { name, size, folder: is_folder, .. } in entries {
            let path = format!("{folder}/{name}");
            let is_epub = !is_folder && name.to_ascii_lowercase().ends_with(".epub");
            let place = if is_epub { place::read(&path, host).map(place::Place::to_json) } else { None };
            let item = json!({ "path": path, "size": size, "folder": is_folder, "place": place });
            if !reply.write(format!("{separator}{item}").as_bytes(), connection, host) {
                break;
            }
            separator = ",";
            if is_folder {
                left.push(path);
            }
        }
    }
    reply.write(b"]}", connection, host);
    reply.end(complete, connection, host)
}
