//! What each address does.

use std::io;
use std::net::Ipv4Addr;

use crate::assets::ASSETS;
use crate::documents::{self, Document};
use crate::http::{Chunks, Connection, Request};
use crate::place::{self, Place};
use crate::{Host, Session, files, path};

const JSON: &str = "application/json";
const MAX_JSON: u64 = 16 * 1024;
const BLOCK: usize = 8 * 1024;

type Failure = (&'static str, String);

const BAD: &str = "400 Bad Request";
const FORBIDDEN: &str = "403 Forbidden";
const MISSING: &str = "404 Not Found";
const CONFLICT: &str = "409 Conflict";
const FAILED: &str = "500 Internal Server Error";

fn fail<T>(status: &'static str, message: &str) -> Result<T, Failure> {
    Err((status, message.into()))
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
        // On the hotspot every name leads here; a phone checks one to decide whether to open a page.
        return match host.hotspot_address() {
            Some(address) if request.method == "GET" => {
                connection.head("302 Found", &format!("Location: http://{address}/\r\nContent-Length: 0\r\n"), host)
            }
            _ => reply_error(connection, "421 Misdirected Request", "Open the address shown on the reader", host),
        };
    }
    let reads = request.method == "GET";
    let own = format!("{}://{}", connection.scheme(), request.host);
    if !reads && request.origin.as_ref().is_some_and(|origin| *origin != own) {
        return reply_error(connection, FORBIDDEN, "Another site cannot change this reader", host);
    }

    let result = match (request.method.as_str(), request.path.as_str()) {
        ("GET", "/api/files") => return list(request, connection, host),
        ("GET", "/api/file") => return download(request, connection, host),
        ("GET", "/api/place") => return read_place(request, connection, host),
        ("GET", "/paperside.cer") => match host.certificate() {
            // With this type Safari offers to install it.
            Some(certificate) => {
                return connection.reply("200 OK", "application/x-x509-ca-cert", &certificate, host);
            }
            None => fail(MISSING, "This reader has no certificate"),
        },
        ("POST", "/api/place") => change_place(request, connection, host),
        ("PUT", "/api/file") => upload(request, connection, host),
        ("DELETE", "/api/file") => remove(request, host),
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

fn reply_error(connection: &mut Connection, status: &str, message: &str, host: &mut dyn Host) -> io::Result<()> {
    connection.reply(status, JSON, format!("{{\"error\":{}}}", quote(message)).as_bytes(), host)
}

fn read_document(document: Document, connection: &mut Connection, host: &mut dyn Host) -> io::Result<()> {
    let json = documents::read(document, host).to_string();
    connection.reply("200 OK", JSON, json.as_bytes(), host)
}

fn change(
    document: Document,
    request: &Request,
    connection: &mut Connection,
    host: &mut dyn Host,
) -> Result<(), Failure> {
    let json = read_json(request, connection, host)?;
    let result = if request.method == "DELETE" {
        documents::delete(document, &json, host)
    } else {
        documents::update(document, &json, host)
    };
    result.map_err(|message| (BAD, message))
}

fn read_json(request: &Request, connection: &mut Connection, host: &mut dyn Host) -> Result<Vec<u8>, Failure> {
    let length = request.length.unwrap_or(0);
    if request.chunked || length == 0 || length > MAX_JSON {
        return fail(BAD, "Bad request");
    }
    let mut json = vec![0; length as usize];
    connection.read_body(&mut json, host).map_err(|_| (BAD, "The connection was lost".into()))?;
    Ok(json)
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
    if place::write(&path, place, host) { Ok(()) } else { fail(FAILED, "The place could not be saved") }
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

fn download(request: &Request, connection: &mut Connection, host: &mut dyn Host) -> io::Result<()> {
    let opened = allowed_item(request, "path", host).and_then(|path| match host.find(&path) {
        Some(entry) if !entry.folder && host.open(&path) => Ok(entry),
        _ => fail(MISSING, "This file is gone"),
    });
    let entry = match opened {
        Ok(entry) => entry,
        Err((status, message)) => return reply_error(connection, status, &message, host),
    };
    let result = send_file(&entry.name, entry.size, connection, host);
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
    let Some(size) = request.length.filter(|_| !request.chunked) else {
        return fail("411 Length Required", "The size of the file is unknown");
    };
    match host.find(&path) {
        Some(entry) if entry.folder => return fail(CONFLICT, "A folder has this name"),
        Some(_) if request.query("replace") != Some("1") => return fail(CONFLICT, "This file is already there"),
        _ => {}
    }
    // A lost connection must never leave half a book, or damage the one it replaces.
    let part = format!("{path}.part");
    if path::clean(&part).is_none() {
        return fail(BAD, "This name is too long");
    }
    if !host.create(&part) {
        return fail(FAILED, "The card could not be written");
    }
    let received = receive_file(size, connection, host);
    let closed = host.close();
    let result = match received {
        Ok(()) if !closed => fail(FAILED, "The card could not be written"),
        Ok(()) if files::finish_upload(&part, &path, host) => return Ok(()),
        Ok(()) => fail(FAILED, "The file could not be saved"),
        Err(failure) => Err(failure),
    };
    // If the old file is already gone, the part is the only copy.
    if received_only_copy(&result, &path, host) {
        return fail(FAILED, "The file is saved with .part at the end of its name");
    }
    files::remove(&part, host);
    result
}

fn received_only_copy(result: &Result<(), Failure>, path: &str, host: &mut dyn Host) -> bool {
    matches!(result, Err((_, message)) if message == "The file could not be saved") && host.find(path).is_none()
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
    match host.find(&path) {
        None => fail(MISSING, "This file is gone"),
        Some(entry) if entry.folder && request.query("all") != Some("1") && !is_empty(&path, host) => {
            fail(CONFLICT, "This folder is not empty")
        }
        Some(_) if files::remove(&path, host) => Ok(()),
        Some(entry) if entry.folder => fail(FAILED, "The folder could not be deleted completely"),
        Some(_) => fail(FAILED, "The file could not be deleted"),
    }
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
    if files::rename(&from, &to, host) { Ok(()) } else { fail(FAILED, "It could not be renamed") }
}
