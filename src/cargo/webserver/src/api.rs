//! What each address does.

use std::io;
use std::net::Ipv4Addr;

use crate::apps;
use crate::assets::ASSETS;
use crate::documents::{self, Document};
use crate::http::{Chunks, Connection, Request};
use crate::place::{self, Place};
use crate::profile::profile;
use crate::{Hold, Host, Session, files, library, path};

const JSON: &str = "application/json";
const MAX_JSON: u64 = 16 * 1024;
const BLOCK: usize = 8 * 1024;

pub type Failure = (&'static str, String);

pub const BAD: &str = "400 Bad Request";
const FORBIDDEN: &str = "403 Forbidden";
pub const MISSING: &str = "404 Not Found";
pub const CONFLICT: &str = "409 Conflict";
/// The app tries these two again by itself.
const OPEN: &str = "423 Locked";
const BUSY: &str = "503 Service Unavailable";
const ELSEWHERE: &str = "416 Range Not Satisfiable";
pub const FAILED: &str = "500 Internal Server Error";
/// Uploads stay here until they are complete, so what a lost connection leaves is not among the books.
const PARTS: &str = "/.paperside";

pub fn fail<T>(status: &'static str, message: &str) -> Result<T, Failure> {
    Err((status, message.into()))
}

/// Does what must not meet the reader in the middle of its own work. The file at `path` is not open meanwhile.
pub fn held<T>(
    path: Option<&str>,
    host: &mut dyn Host,
    work: impl FnOnce(&mut dyn Host) -> Result<T, Failure>,
) -> Result<T, Failure> {
    let result = match host.hold(path) {
        Hold::Busy => return fail(BUSY, "Picco is busy"),
        Hold::Open => fail(OPEN, "This book is open on Picco"),
        Hold::Held => work(host),
    };
    host.release();
    result
}

/// For the screens of Picco, which do the same with a book as a phone does. Returns whether it was done.
pub fn delete_book(path: &str, host: &mut dyn Host) -> bool {
    let remove = |host: &mut dyn Host| if files::remove(path, host) { Ok(()) } else { fail(FAILED, "") };
    held(Some(path), host, remove).is_ok()
}

/// The book opens at its beginning again.
pub fn start_over(path: &str, host: &mut dyn Host) -> bool {
    let beginning = Place { chapter: 0, offset: Some(0), part: 0.0 };
    let write = |host: &mut dyn Host| if place::write(path, beginning, host) { Ok(()) } else { fail(FAILED, "") };
    held(Some(path), host, write).is_ok()
}

/// Answers one request, and returns the connection if there can be another.
pub fn serve(session: Box<dyn Session>, host: &mut dyn Host) -> io::Result<Option<Box<dyn Session>>> {
    let mut connection = Connection::new(session)?;
    match connection.read_request(host)? {
        None => reply_error(&mut connection, BAD, "Bad request", host)?,
        Some(request) => answer(&request, &mut connection, host)?,
    }
    connection.finish(host)
}

fn answer(request: &Request, connection: &mut Connection, host: &mut dyn Host) -> io::Result<()> {
    if !is_own_name(&request.host) {
        // An iPhone asks this in every network, and by itself comes back only to those that answer.
        if request.host == "captive.apple.com" && request.path == "/hotspot-detect.html" {
            let page = "<HTML><HEAD><TITLE>Success</TITLE></HEAD><BODY>Success</BODY></HTML>";
            return connection.reply("200 OK", "text/html", page.as_bytes(), host);
        }
        return reply_error(connection, "421 Misdirected Request", "Open the address shown on the reader", host);
    }
    if request.path.starts_with("/api/") {
        host.question(connection.peer());
    }
    let reads = request.method == "GET";
    let own = format!("{}://{}", connection.scheme(), request.host);
    if !reads && request.origin.as_ref().is_some_and(|origin| *origin != own) {
        return reply_error(connection, FORBIDDEN, "Another site cannot change this reader", host);
    }

    if let Some(answered) = apps::answer(request, connection, host) {
        return answered;
    }
    let result = match (request.method.as_str(), request.path.as_str()) {
        ("GET", "/api/files") => return list(request, connection, host),
        ("GET", "/api/file") => return download(request, connection, host),
        ("GET", "/api/place") => return read_place(request, connection, host),
        ("GET", "/api/library") => match library::card(host) {
            Some(card) => return library::send(&card, connection, host),
            None => fail(FAILED, "The card could not be read"),
        },
        ("GET", "/api/part") => return read_part(request, connection, host),
        ("GET", "/paperside.cer") => match host.certificate() {
            // With this type Safari offers to install it.
            Some(certificate) => {
                return connection.reply("200 OK", "application/x-x509-ca-cert", &certificate, host);
            }
            None => fail(MISSING, "This reader has no certificate"),
        },
        ("GET", "/paperside.mobileconfig") => match host.certificate() {
            Some(certificate) => {
                let network = host.own_network(connection.peer());
                let profile = profile(&certificate, network.as_ref());
                return connection.reply("200 OK", "application/x-apple-aspen-config", profile.as_bytes(), host);
            }
            None => fail(MISSING, "This reader has no certificate"),
        },
        ("POST", "/api/place") => change_place(request, connection, host),
        ("PUT", "/api/file") => upload(request, connection, host),
        ("DELETE", "/api/file") => remove(request, host),
        ("PUT", "/api/part") => receive_firmware(request, connection, host),
        ("POST", "/api/update") => update(request, host),
        // Nothing on Picco tells of it, as it does of new firmware.
        ("PUT", "/api/apps") => receive_part(request, connection, host).map(drop),
        ("POST", "/api/apps") => install_app(request, host),
        ("POST", "/api/clock") => set_clock(request, connection, host),
        ("POST", "/api/folder") => create_folder(request, host),
        ("POST", "/api/move") => rename(request, host),
        (method, address) => {
            if let Some(document) = document(address) {
                match method {
                    "GET" => return read_document(document, connection, host),
                    "POST" | "DELETE" if document != Document::Status => change(document, request, connection, host),
                    _ => fail("405 Method Not Allowed", "Not possible here"),
                }
            } else if let Some(asset) = ASSETS.iter().find(|asset| reads && asset.path == address) {
                let tag = format!("\"{:016x}\"", asset.tag);
                if request.if_none_match.as_deref() == Some(&tag) {
                    return connection.head("304 Not Modified", &format!("ETag: {tag}\r\n"), host);
                }
                let (kind, length) = (asset.kind, asset.bytes.len());
                let encoding = if asset.gzip { "Content-Encoding: gzip\r\n" } else { "" };
                // The iPhone keeps the app and opens it without the reader. The app itself asks for a newer one.
                let headers = format!(
                    "Content-Type: {kind}\r\nContent-Length: {length}\r\n{encoding}Cache-Control: max-age=31536000\r\nETag: {tag}\r\n"
                );
                connection.head("200 OK", &headers, host)?;
                return connection.send(asset.bytes, host);
            } else {
                fail(MISSING, "Not found")
            }
        }
    };
    match result {
        Ok(()) => connection.reply("200 OK", JSON, b"{}", host),
        Err((status, message)) => reply_error(connection, status, &message, host),
    }
}

/// Other names could be a site that points its own address at the reader.
fn is_own_name(host: &str) -> bool {
    let name = host.split(':').next().unwrap_or_default();
    name.parse::<Ipv4Addr>().is_ok() || name.ends_with(".local") || name == "localhost"
}

fn document(address: &str) -> Option<Document> {
    Some(match address {
        "/api/status" => Document::Status,
        "/api/settings" => Document::Settings,
        "/api/wifi" => Document::Wifi,
        "/api/catalogs" => Document::Catalogs,
        _ => return None,
    })
}

fn quote(text: &str) -> String {
    serde_json::Value::from(text).to_string()
}

pub fn reply_error(connection: &mut Connection, status: &str, message: &str, host: &mut dyn Host) -> io::Result<()> {
    connection.reply(status, JSON, format!("{{\"error\":{}}}", quote(message)).as_bytes(), host)
}

fn read_document(document: Document, connection: &mut Connection, host: &mut dyn Host) -> io::Result<()> {
    let json = match document {
        Document::Status => {
            let mut status = documents::read(document, host);
            status["direct"] = host.own_network(connection.peer()).is_some().into();
            Ok(status)
        }
        _ => held(None, host, |host| Ok(documents::read(document, host))),
    };
    match json {
        Ok(json) => connection.reply("200 OK", JSON, json.to_string().as_bytes(), host),
        Err((status, message)) => reply_error(connection, status, &message, host),
    }
}

fn change(
    document: Document,
    request: &Request,
    connection: &mut Connection,
    host: &mut dyn Host,
) -> Result<(), Failure> {
    let json = read_json(request, connection, host)?;
    held(None, host, |host| {
        let result = if request.method == "DELETE" {
            documents::delete(document, &json, host)
        } else {
            documents::update(document, &json, host)
        };
        result.map_err(|message| (BAD, message))
    })
}

/// A phone knows the time everywhere, and Picco only from it.
fn set_clock(request: &Request, connection: &mut Connection, host: &mut dyn Host) -> Result<(), Failure> {
    let json = serde_json::from_slice::<serde_json::Value>(&read_json(request, connection, host)?).unwrap_or_default();
    // No place on earth is further away from UTC.
    let minutes = |name: &str| json[name].as_i64().filter(|minutes| minutes.abs() <= 15 * 60);
    let (Some(seconds), Some(offset), Some(later)) = (json["now"].as_i64(), minutes("offset"), minutes("later")) else {
        return fail(BAD, "Bad request");
    };
    host.set_clock(seconds, offset as i32, later as i32);
    Ok(())
}

fn read_json(request: &Request, connection: &mut Connection, host: &mut dyn Host) -> Result<Vec<u8>, Failure> {
    let json = receive_body(request, MAX_JSON, connection, host)?;
    if json.is_empty() { fail(BAD, "Bad request") } else { Ok(json) }
}

/// Something small, which has room in the memory.
pub fn receive_body(
    request: &Request,
    most: u64,
    connection: &mut Connection,
    host: &mut dyn Host,
) -> Result<Vec<u8>, Failure> {
    let length = request.length.unwrap_or(0);
    if request.chunked || length > most {
        return fail(BAD, "Bad request");
    }
    let mut body = vec![0; length as usize];
    let mut read = 0;
    while read < body.len() {
        match connection.read_body(&mut body[read..], host) {
            Ok(count @ 1..) => read += count,
            _ => return fail(BAD, "The connection was lost"),
        }
    }
    Ok(body)
}

pub fn reply_json(connection: &mut Connection, json: &serde_json::Value, host: &mut dyn Host) -> io::Result<()> {
    connection.reply("200 OK", JSON, json.to_string().as_bytes(), host)
}

fn allowed(request: &Request, name: &str, host: &mut dyn Host) -> Result<String, Failure> {
    let Some(path) = request.query(name).and_then(path::clean) else {
        return fail(BAD, "This name cannot be used");
    };
    if host.is_protected(path) {
        return fail(FORBIDDEN, "This is a system file");
    }
    Ok(path.into())
}

/// Like [`allowed`], but never the card itself.
fn allowed_item(request: &Request, name: &str, host: &mut dyn Host) -> Result<String, Failure> {
    match allowed(request, name, host)?.as_str() {
        "/" => fail(BAD, "This name cannot be used"),
        path => Ok(path.into()),
    }
}

/// The book whose place is meant. Other formats have no characters to count.
fn allowed_book(request: &Request, host: &mut dyn Host) -> Result<String, Failure> {
    let path = allowed_item(request, "path", host)?;
    if !path.to_ascii_lowercase().ends_with(".epub") {
        return fail(BAD, "The place in this file is not known");
    }
    if host.find(&path).is_none() { fail(MISSING, "This file is gone") } else { Ok(path) }
}

fn read_place(request: &Request, connection: &mut Connection, host: &mut dyn Host) -> io::Result<()> {
    match allowed_book(request, host) {
        Ok(path) => {
            let place = place::read(&path, host).map_or(serde_json::Value::Null, Place::to_json);
            connection.reply("200 OK", JSON, place.to_string().as_bytes(), host)
        }
        Err((status, message)) => reply_error(connection, status, &message, host),
    }
}

fn change_place(request: &Request, connection: &mut Connection, host: &mut dyn Host) -> Result<(), Failure> {
    let path = allowed_book(request, host)?;
    let Some(place) = Place::from_json(&read_json(request, connection, host)?) else {
        return fail(BAD, "Bad request");
    };
    if host.hold(Some(&path)) == Hold::Busy {
        return fail(BUSY, "Picco is busy");
    }
    let written = place::write(&path, place, host);
    host.release();
    if written { Ok(()) } else { fail(FAILED, "The place could not be saved") }
}

fn list(request: &Request, connection: &mut Connection, host: &mut dyn Host) -> io::Result<()> {
    let folder = match allowed(request, "path", host) {
        Ok(folder) => folder,
        Err((status, message)) => return reply_error(connection, status, &message, host),
    };
    let mut entries = Vec::new();
    let found = host.list(&folder, &mut |entry| {
        if !entry.hidden {
            entries.push(entry);
        }
        true
    });
    if !found {
        return reply_error(connection, MISSING, "This folder is gone", host);
    }
    let headers = format!("Content-Type: {JSON}\r\nTransfer-Encoding: chunked\r\nCache-Control: no-store\r\n");
    connection.head("200 OK", &headers, host)?;
    let mut reply = Chunks::new();
    reply.write(b"[", connection, host);
    let mut separator = "";
    for entry in entries {
        let (name, size, folder) = (quote(&entry.name), entry.size, entry.folder);
        let item = format!("{separator}{{\"name\":{name},\"size\":{size},\"folder\":{folder}}}");
        reply.write(item.as_bytes(), connection, host);
        separator = ",";
    }
    reply.write(b"]", connection, host);
    reply.end(true, connection, host)
}

/// The whole file, or a piece of it: a book goes on where it was cut, and lets other questions in between.
fn download(request: &Request, connection: &mut Connection, host: &mut dyn Host) -> io::Result<()> {
    let number = |name: &str, otherwise: u64| match request.query(name) {
        Some(value) => value.parse().or_else(|_| fail(BAD, "Bad request")),
        None => Ok(otherwise),
    };
    let opened = allowed_item(request, "path", host).and_then(|path| {
        let (from, most) = (number("from", 0)?, number("most", u64::MAX)?);
        match host.find(&path) {
            Some(entry) if !entry.folder && from > entry.size => fail(ELSEWHERE, "The file ends before this"),
            Some(entry) if !entry.folder && host.open(&path, from) => Ok((entry.name, most.min(entry.size - from))),
            _ => fail(MISSING, "This file is gone"),
        }
    });
    let (name, size) = match opened {
        Ok(piece) => piece,
        Err((status, message)) => return reply_error(connection, status, &message, host),
    };
    let result = send_file(&name, size, connection, host);
    host.close();
    result
}

fn send_file(name: &str, size: u64, connection: &mut Connection, host: &mut dyn Host) -> io::Result<()> {
    let mut encoded = String::new();
    for byte in name.bytes() {
        if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
            encoded.push(byte.into());
        } else {
            encoded.push_str(&format!("%{byte:02X}"));
        }
    }
    let headers = format!(
        "Content-Type: application/octet-stream\r\nContent-Length: {size}\r\nCache-Control: no-store\r\n\
         Content-Disposition: attachment; filename*=UTF-8''{encoded}\r\n"
    );
    connection.head("200 OK", &headers, host)?;
    let mut block = vec![0; BLOCK];
    let mut left = size;
    while left > 0 {
        let wanted = left.min(BLOCK as u64) as usize;
        match host.read(&mut block[..wanted]) {
            Some(count @ 1..) => {
                connection.send(&block[..count], host)?;
                left -= count as u64;
            }
            _ => return Err(io::ErrorKind::UnexpectedEof.into()),
        }
    }
    Ok(())
}

fn upload(request: &Request, connection: &mut Connection, host: &mut dyn Host) -> Result<(), Failure> {
    let path = allowed_item(request, "path", host)?;
    match host.find(&path) {
        Some(entry) if entry.folder => return fail(CONFLICT, "A folder has this name"),
        Some(_) if request.query("replace") != Some("1") => return fail(CONFLICT, "This file is already there"),
        _ => {}
    }
    let part = receive_part(request, connection, host)?;
    held(Some(&path), host, |host| {
        if files::finish_upload(&part, &path, host) { Ok(()) } else { fail(FAILED, "The file could not be saved") }
    })
}

/// A lost connection must never leave half a book, or damage the one it replaces. What has arrived stays, and the
/// next try goes on from there.
fn receive_part(request: &Request, connection: &mut Connection, host: &mut dyn Host) -> Result<String, Failure> {
    let Some(size) = request.length.filter(|_| !request.chunked) else {
        return fail("411 Length Required", "The size of the file is unknown");
    };
    let part = part(request)?;
    let from = request.query("from").map_or(Some(0), |from| from.parse().ok());
    if from != Some(if from == Some(0) { 0 } else { size_of(&part, host) }) {
        return fail(ELSEWHERE, "The upload goes on from another place");
    }
    // Safari can lose what is in a file that it keeps, and then it sends nothing and calls that a success.
    if request.query("size").is_some_and(|whole| whole.parse().ok() != from.map(|from| from + size)) {
        return fail(ELSEWHERE, "Part of the file is missing");
    }
    let new = from == Some(0);
    if new && !remove_parts(host) {
        return fail(FAILED, "The card could not be written");
    }
    if !host.create(&part, new) {
        return fail(FAILED, "The card could not be written");
    }
    let received = receive_file(size, connection, host);
    if !host.close() {
        return fail(FAILED, "The card could not be written");
    }
    received.map(|()| part)
}

fn receive_firmware(request: &Request, connection: &mut Connection, host: &mut dyn Host) -> Result<(), Failure> {
    host.receiving(true);
    let received = receive_part(request, connection, host);
    if received.is_err() {
        host.receiving(false);
    }
    received.map(drop)
}

/// Installs the firmware that came before this as a part. Picco starts again with it by itself.
fn update(request: &Request, host: &mut dyn Host) -> Result<(), Failure> {
    let part = part(request)?;
    if size_of(&part, host) == 0 {
        return fail(MISSING, "The update is gone");
    }
    held(None, host, |host| {
        let installed = host.install(&part).map_err(|message| (BAD, message));
        // A broken one must not come up again.
        host.remove_file(&part);
        installed
    })
}

/// Installs the app that came before this as a part, in place of an older one.
fn install_app(request: &Request, host: &mut dyn Host) -> Result<(), Failure> {
    let part = part(request)?;
    if size_of(&part, host) == 0 {
        return fail(MISSING, "The app is gone");
    }
    held(None, host, |host| {
        if host.find(apps::FOLDER).is_none() && !host.create_folder(apps::FOLDER) {
            return fail(FAILED, "The card could not be written");
        }
        let installed = host.install_app(&part).map_err(|message| (BAD, message));
        if installed.is_err() {
            host.remove_file(&part);
        }
        host.apps_changed();
        installed
    })
}

/// The app names an upload after what is in the file, so that nothing is ever added to another one.
fn part(request: &Request) -> Result<String, Failure> {
    let id = request.query("id").unwrap_or("0");
    if id.is_empty() || id.len() > 32 || !id.bytes().all(|byte| byte.is_ascii_alphanumeric()) {
        return fail(BAD, "Bad request");
    }
    Ok(format!("{PARTS}/{id}.part"))
}

fn size_of(path: &str, host: &mut dyn Host) -> u64 {
    host.find(path).map_or(0, |entry| entry.size)
}

fn read_part(request: &Request, connection: &mut Connection, host: &mut dyn Host) -> io::Result<()> {
    match part(request) {
        Ok(part) => {
            let json = format!("{{\"size\":{}}}", size_of(&part, host));
            connection.reply("200 OK", JSON, json.as_bytes(), host)
        }
        Err((status, message)) => reply_error(connection, status, &message, host),
    }
}

/// Uploads go one after another, so a new one means that nobody goes on with the last.
fn remove_parts(host: &mut dyn Host) -> bool {
    let mut old = Vec::new();
    if !host.list(PARTS, &mut |entry| {
        if entry.name.ends_with(".part") {
            old.push(format!("{PARTS}/{}", entry.name));
        }
        true
    }) {
        return host.create_folder(PARTS);
    }
    old.iter().all(|part| host.remove_file(part))
}

fn receive_file(size: u64, connection: &mut Connection, host: &mut dyn Host) -> Result<(), Failure> {
    let mut block = vec![0; BLOCK];
    let mut left = size;
    while left > 0 {
        let count = connection.read_body(&mut block, host).map_err(|_| (BAD, "The connection was lost".into()))?;
        if !host.write(&block[..count]) {
            return fail("507 Insufficient Storage", "The card is full");
        }
        left -= count as u64;
    }
    Ok(())
}

fn remove(request: &Request, host: &mut dyn Host) -> Result<(), Failure> {
    let path = allowed_item(request, "path", host)?;
    held(Some(&path), host, |host| match host.find(&path) {
        None => fail(MISSING, "This file is gone"),
        Some(entry) if entry.folder && request.query("all") != Some("1") && !is_empty(&path, host) => {
            fail(CONFLICT, "This folder is not empty")
        }
        Some(_) if files::remove(&path, host) => Ok(()),
        Some(entry) if entry.folder => fail(FAILED, "The folder could not be deleted completely"),
        Some(_) => fail(FAILED, "The file could not be deleted"),
    })
}

fn is_empty(folder: &str, host: &mut dyn Host) -> bool {
    let mut empty = true;
    host.list(folder, &mut |entry| {
        empty = entry.hidden;
        empty
    }) && empty
}

fn create_folder(request: &Request, host: &mut dyn Host) -> Result<(), Failure> {
    let path = allowed_item(request, "path", host)?;
    if host.find(&path).is_some() {
        return fail(CONFLICT, "This name is taken");
    }
    if host.create_folder(&path) { Ok(()) } else { fail(FAILED, "The folder could not be created") }
}

fn rename(request: &Request, host: &mut dyn Host) -> Result<(), Failure> {
    let from = allowed_item(request, "from", host)?;
    let to = allowed_item(request, "to", host)?;
    if host.find(&from).is_none() {
        return fail(MISSING, "This file is gone");
    }
    if to.starts_with(&format!("{from}/")) {
        return fail(BAD, "A folder cannot be inside itself");
    }
    if host.find(&to).is_some() {
        return fail(CONFLICT, "This name is taken");
    }
    held(Some(&from), host, |host| {
        if files::rename(&from, &to, host) { Ok(()) } else { fail(FAILED, "It could not be renamed") }
    })
}
