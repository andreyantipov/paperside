//! Real requests over real sockets.

mod support;

use std::io::{Read, Write};
use std::net::{Shutdown, TcpStream};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::thread::{self, JoinHandle};
use std::time::Duration;
use std::{env, fs, process};

use paperside_webserver::{OwnNetwork, Server, Value};
use rustls::{ClientConfig, ClientConnection, RootCertStore, StreamOwned};
use support::{Folder, encryption};

struct Reader {
    port: u16,
    secure_port: u16,
    root: PathBuf,
    host: Arc<Mutex<Folder>>,
    running: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Reader {
    fn start() -> Self {
        static COUNT: AtomicU32 = AtomicU32::new(0);
        let id = COUNT.fetch_add(1, Ordering::Relaxed);
        let root = env::temp_dir().join(format!("paperside-{}-{id}", process::id()));
        fs::create_dir_all(&root).unwrap();
        let host = Arc::new(Mutex::new(Folder::new(root.clone())));
        let running = Arc::new(AtomicBool::new(true));
        let (tell, ports) = mpsc::channel();
        let thread = thread::spawn({
            let (host, running) = (host.clone(), running.clone());
            move || {
                // Its connections stay in the thread that made them.
                let mut server = Server::bind("127.0.0.1:0").unwrap();
                server.bind_secure("127.0.0.1:0").unwrap();
                tell.send((server.port().unwrap(), server.secure_port().unwrap())).unwrap();
                while running.load(Ordering::Relaxed) {
                    if !server.poll(&mut *host.lock().unwrap()) {
                        thread::sleep(Duration::from_millis(1));
                    }
                }
            }
        });
        let (port, secure_port) = ports.recv().unwrap();
        host.lock().unwrap().secure_address = Some(format!("https://localhost:{secure_port}"));
        Self { port, secure_port, root, host, running, thread: Some(thread) }
    }

    fn connect(&self) -> TcpStream {
        let stream = TcpStream::connect(("127.0.0.1", self.port)).unwrap();
        stream.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        stream
    }

    fn raw(&self, request: &[u8]) -> (u16, String) {
        let mut stream = self.connect();
        stream.write_all(request).unwrap();
        stream.shutdown(Shutdown::Write).unwrap(); // It has nothing more to ask.
        let mut reply = Vec::new();
        stream.read_to_end(&mut reply).unwrap();
        let reply = String::from_utf8_lossy(&reply).into_owned();
        (reply.split(' ').nth(1).unwrap().parse().unwrap(), reply)
    }

    /// As a phone that trusts what `/paperside.cer` gives it.
    fn secure(&self) -> StreamOwned<ClientConnection, TcpStream> {
        let mut stream = self.connect();
        stream.write_all(b"GET /paperside.cer HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n").unwrap();
        let mut reply = Vec::new();
        stream.read_to_end(&mut reply).unwrap();
        let body = reply.windows(4).position(|part| part == b"\r\n\r\n").unwrap() + 4;
        let mut trusted = RootCertStore::empty();
        trusted.add(reply[body..].to_vec().into()).unwrap();
        let config = ClientConfig::builder_with_provider(encryption::provider());
        let config = config.with_safe_default_protocol_versions().unwrap();
        let config = config.with_root_certificates(trusted).with_no_client_auth();
        let client = ClientConnection::new(Arc::new(config), "localhost".try_into().unwrap()).unwrap();
        let socket = TcpStream::connect(("127.0.0.1", self.secure_port)).unwrap();
        socket.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        StreamOwned::new(client, socket)
    }

    /// How many files and folders are left on the card, besides what the reader keeps for itself.
    fn shown(&self) -> usize {
        let hidden = |name: &str| name.starts_with('.');
        fs::read_dir(&self.root)
            .unwrap()
            .filter(|item| !hidden(&item.as_ref().unwrap().file_name().to_string_lossy()))
            .count()
    }

    fn ask(&self, method: &str, target: &str, body: &[u8]) -> (u16, String) {
        let head = format!("{method} {target} HTTP/1.1\r\nHost: 192.168.4.1\r\nContent-Length: {}\r\n\r\n", body.len());
        self.raw(&[head.as_bytes(), body].concat())
    }
}

impl Drop for Reader {
    fn drop(&mut self) {
        self.running.store(false, Ordering::Relaxed);
        let _ = self.thread.take().unwrap().join();
        let _ = fs::remove_dir_all(&self.root);
    }
}

#[test]
fn serves_the_app_for_the_iphone_to_keep() {
    let reader = Reader::start();
    for path in ["/", "/app.css", "/app.js", "/manifest.webmanifest", "/icon.png"] {
        assert_eq!(reader.ask("GET", path, b"").0, 200, "{path}");
    }
    let (_, reply) = reader.ask("GET", "/", b"");
    let tag = reply.split("ETag: ").nth(1).unwrap().split("\r\n").next().unwrap();
    let again = format!("GET / HTTP/1.1\r\nHost: crosspoint.local\r\nIf-None-Match: {tag}\r\n\r\n");
    assert_eq!(reader.raw(again.as_bytes()).0, 304);
    assert_eq!(reader.ask("GET", "/nothing", b"").0, 404);
    // The page names its parts with a version, so that a new one is never mixed with an old one.
    let (status, reply) = reader.ask("GET", "/app.js?v=1", b"");
    assert_eq!(status, 200);
    assert!(reply.contains("Cache-Control: max-age=31536000\r\n"), "{}", &reply[..300]);
}

#[test]
fn shares_the_place_in_a_book_with_the_reader() {
    let reader = Reader::start();
    let cache = reader.root.join(".crosspoint/cache_a.epub");
    fs::create_dir_all(reader.root.join(".crosspoint")).unwrap();
    fs::write(reader.root.join("a.epub"), "book").unwrap();
    let place = || {
        let (status, reply) = reader.ask("GET", "/api/place?path=/a.epub", b"");
        assert_eq!(status, 200);
        reply.split("\r\n\r\n").nth(1).unwrap().to_owned()
    };
    assert_eq!(place(), "null");

    // From the iPhone, for a book that the reader never opened.
    let sent = br#"{"chapter":3,"offset":70000,"part":0.25}"#;
    assert_eq!(reader.ask("POST", "/api/place?path=/a.epub", sent).0, 200);
    let bytes = [3, 0, 250, 0, 232, 3, 112, 17, 1, 0];
    assert_eq!(fs::read(cache.join("progress.bin")).unwrap(), bytes);
    assert_eq!(place(), r#"{"chapter":3,"offset":70000,"part":0.25}"#);

    // From the reader: page 1 of 4, then a chapter whose pages are not counted, then the end of the book.
    fs::write(cache.join("progress.bin"), [2, 0, 1, 0, 4, 0, 9, 0, 0, 0]).unwrap();
    assert_eq!(place(), r#"{"chapter":2,"offset":9,"part":0.25}"#);
    fs::write(cache.join("progress.bin"), [2, 0, 255, 255]).unwrap();
    assert_eq!(place(), r#"{"chapter":2,"offset":null,"part":0.0}"#);
    fs::write(cache.join("progress.bin"), [9, 0, 0, 0, 0, 0]).unwrap();
    assert_eq!(place(), r#"{"chapter":9,"offset":null,"part":0.0}"#);
    fs::write(cache.join("progress.bin"), [9]).unwrap();
    assert_eq!(place(), "null");

    // The pages of that chapter are made again, those of the others stay.
    fs::create_dir(cache.join("sections")).unwrap();
    for chapter in [2, 3] {
        fs::write(cache.join(format!("sections/{chapter}.bin")), "pages").unwrap();
    }
    assert_eq!(reader.ask("POST", "/api/place?path=/a.epub", sent).0, 200);
    assert!(cache.join("sections/2.bin").exists() && !cache.join("sections/3.bin").exists());

    for bad in [&b"{}"[..], br#"{"chapter":70000,"offset":0,"part":0}"#, br#"{"chapter":1,"offset":0,"part":2}"#] {
        assert_eq!(reader.ask("POST", "/api/place?path=/a.epub", bad).0, 400);
    }
    assert_eq!(reader.ask("GET", "/api/place?path=/b.epub", b"").0, 404);
    assert_eq!(reader.ask("GET", "/api/place?path=/a.txt", b"").0, 400);
}

#[test]
fn a_phone_sets_the_clock() {
    let reader = Reader::start();
    let time = br#"{"now":1798761600,"offset":60,"later":120}"#;
    assert_eq!(reader.ask("POST", "/api/clock", time).0, 200);
    assert_eq!(fs::read_to_string(reader.root.join("clock")).unwrap(), "1798761600 60 120");
    for wrong in [&br#"{"now":1}"#[..], br#"{"now":1,"offset":60,"later":9999}"#, b"[]", b"?"] {
        assert_eq!(reader.ask("POST", "/api/clock", wrong).0, 400);
    }
}

#[test]
fn keeps_a_book_from_upload_to_deletion() {
    let reader = Reader::start();
    let book: Vec<u8> = (0..100_000_u32).map(|n| (n % 251) as u8).collect();
    assert_eq!(reader.ask("POST", "/api/folder?path=/Books", b"").0, 200);
    assert_eq!(reader.ask("PUT", "/api/file?path=/Books/%C3%89t%C3%A9.epub", &book).0, 200);
    assert_eq!(fs::read(reader.root.join("Books/Été.epub")).unwrap(), book);
    let (_, list) = reader.ask("GET", "/api/files?path=/Books", b"");
    assert!(list.contains(r#"[{"name":"Été.epub","size":100000,"folder":false}]"#), "{list}");

    let mut stream = reader.connect();
    stream
        .write_all(
            b"GET /api/file?path=/Books/%C3%89t%C3%A9.epub HTTP/1.1\r\nHost: a.local\r\nConnection: close\r\n\r\n",
        )
        .unwrap();
    let mut reply = Vec::new();
    stream.read_to_end(&mut reply).unwrap();
    assert!(reply.ends_with(&book));

    assert_eq!(reader.ask("DELETE", "/api/file?path=/Books", b"").0, 409);
    assert_eq!(reader.ask("POST", "/api/move?from=/Books/%C3%89t%C3%A9.epub&to=/b.epub", b"").0, 200);
    assert_eq!(reader.ask("DELETE", "/api/file?path=/b.epub", b"").0, 200);
    assert_eq!(reader.ask("DELETE", "/api/file?path=/Books", b"").0, 200);
    assert_eq!(reader.shown(), 0);
}

#[test]
fn renames_and_deletes_a_folder_with_its_books() {
    let reader = Reader::start();
    fs::create_dir_all(reader.root.join("Books/Old")).unwrap();
    fs::write(reader.root.join("Books/Old/a.epub"), "book").unwrap();
    assert_eq!(reader.ask("POST", "/api/move?from=/Books&to=/Books/New", b"").0, 400);
    assert_eq!(reader.ask("POST", "/api/move?from=/Books&to=/Library", b"").0, 200);
    assert_eq!(fs::read(reader.root.join("Library/Old/a.epub")).unwrap(), b"book");
    assert_eq!(reader.ask("DELETE", "/api/file?path=/Library", b"").0, 409);
    assert!(reader.root.join("Library/Old/a.epub").exists());
    assert_eq!(reader.ask("DELETE", "/api/file?path=/&all=1", b"").0, 400);
    assert_eq!(reader.ask("DELETE", "/api/file?path=/Library&all=1", b"").0, 200);
    assert_eq!(reader.shown(), 0);
}

#[test]
fn what_is_kept_about_a_book_follows_it() {
    let reader = Reader::start();
    let at = |path: &str| reader.root.join(path);
    fs::create_dir_all(at("Books")).unwrap();
    for book in ["a", "b"] {
        fs::write(at(&format!("Books/{book}.epub")), book).unwrap();
        fs::create_dir_all(at(&format!(".crosspoint/cache_Books_{book}.epub"))).unwrap();
        fs::write(at(&format!(".crosspoint/cache_Books_{book}.epub/progress")), book).unwrap();
        fs::write(at(&format!(".crosspoint/bookmarks_Books_{book}.epub")), book).unwrap();
    }
    // Something of another book is already where that of the second one would go.
    fs::write(at(".crosspoint/bookmarks_New_b.epub"), "other").unwrap();
    {
        let mut host = reader.host.lock().unwrap();
        host.recent = vec!["/Books/b.epub".into(), "/c.epub".into()];
        host.last_book = "/Books/a.epub".into();
    }
    assert_eq!(reader.ask("POST", "/api/move?from=/Books&to=/New", b"").0, 200);
    let read = |path: &str| fs::read_to_string(at(path)).unwrap();
    assert_eq!(read(".crosspoint/cache_New_a.epub/progress"), "a");
    assert_eq!(read(".crosspoint/cache_New_b.epub/progress"), "b");
    assert_eq!(read(".crosspoint/bookmarks_New_a.epub"), "a");
    assert_eq!(read(".crosspoint/bookmarks_New_b.epub"), "other");
    {
        let host = reader.host.lock().unwrap();
        assert_eq!(host.recent, ["/New/b.epub", "/c.epub"]);
        assert_eq!(host.last_book, "/New/a.epub");
    }

    // A new file under the same name is another book.
    assert_eq!(reader.ask("PUT", "/api/file?path=/New/a.epub&replace=1", b"new").0, 200);
    assert!(!at(".crosspoint/cache_New_a.epub").exists());
}

#[test]
fn deletes_a_folder_with_many_files_in_it() {
    let reader = Reader::start();
    fs::create_dir_all(reader.root.join("Books/Old/Older")).unwrap();
    for n in 0..100 {
        fs::write(reader.root.join(format!("Books/Old/{n}.epub")), "book").unwrap();
    }
    fs::write(reader.root.join("Books/Old/Older/.hidden"), "x").unwrap();
    assert_eq!(reader.ask("DELETE", "/api/file?path=/Books&all=1", b"").0, 200);
    assert_eq!(reader.shown(), 0);
}

#[test]
fn changes_only_what_a_setting_can_be() {
    let reader = Reader::start();
    let (_, list) = reader.ask("GET", "/api/settings", b"");
    for part in [
        r#""key":"fontSize""#,
        r#""options":["Small","Medium","Large"]"#,
        r#""type":"value""#,
        r#""max":40"#,
        r#""value":"Ann""#,
        r#""locked":true"#,
    ] {
        assert!(list.contains(part), "{part} in {list}");
    }
    let change = |body: &str| reader.ask("POST", "/api/settings", body.as_bytes());
    for body in [r#"{"fontSize":2,"margin":40}"#, r#"{"owner":"Eightlet"}"#, r#"{"nightMode":1}"#] {
        assert_eq!(change(body).0, 200, "{body}");
    }
    for (body, message) in [
        (r#"{"fontSize":3}"#, "Font size: this value cannot be used"),
        (r#"{"margin":-1}"#, "Margin: this value cannot be used"),
        (r#"{"margin":"5"}"#, "Margin: this value cannot be used"),
        (r#"{"nightMode":true}"#, "Night mode: this value cannot be used"),
        (r#"{"owner":"Nine char"}"#, "Owner: this value cannot be used"),
        (r#"{"light":0}"#, "Frontlight: the side switch sets it"),
        (r#"{"unknown":1}"#, "There is no such setting"),
        ("[1]", "Bad request"),
        ("{", "Bad request"),
    ] {
        let (status, reply) = change(body);
        assert_eq!(status, 400, "{body}");
        assert!(reply.contains(message), "{body}: {reply}");
    }
    let values: Vec<_> = reader.host.lock().unwrap().settings.iter().map(|setting| setting.value.clone()).collect();
    assert!(matches!(
        &values[..],
        [
            Value::Toggle(1),
            Value::Choice { value: 2, .. },
            Value::Number { value: 40, .. },
            Value::Toggle(1),
            Value::Number { value: 50, .. },
            Value::Text { value, .. }
        ] if value == "Eightlet"
    ));
}

#[test]
fn keeps_networks_and_catalogs_and_never_shows_a_password() {
    let reader = Reader::start();
    let ask = |method: &str, target: &str, body: &str| reader.ask(method, target, body.as_bytes());
    assert_eq!(ask("POST", "/api/wifi", r#"{"ssid":"Caf\u00e9","password":"secret"}"#).0, 200);
    assert_eq!(ask("POST", "/api/wifi", r#"{"password":"secret"}"#).0, 400);
    let (_, list) = ask("GET", "/api/wifi", "");
    assert!(list.contains("Café") && !list.contains("secret"), "{list}");
    assert_eq!(ask("DELETE", "/api/wifi", r#"{"index":0}"#).0, 200);
    for body in [r#"{"index":1}"#, r#"{"index":-1}"#, "{}"] {
        assert_eq!(ask("DELETE", "/api/wifi", body).0, 400, "{body}");
    }
    assert_eq!(reader.host.lock().unwrap().networks[0].ssid, "Café");

    assert_eq!(ask("POST", "/api/catalogs", r#"{"name":"Mine"}"#).0, 400);
    assert_eq!(ask("POST", "/api/catalogs", r#"{"url":"http://a.example","password":"secret"}"#).0, 200);
    let (_, list) = ask("GET", "/api/catalogs", "");
    assert!(list.contains(r#""hasPassword":true"#) && !list.contains("secret"), "{list}");
    assert_eq!(ask("DELETE", "/api/catalogs", r#"{"index":1}"#).0, 200);
    assert_eq!(ask("DELETE", "/api/settings", r#"{"index":1}"#).0, 400);
}

#[test]
fn never_loses_the_book_an_upload_replaces() {
    let reader = Reader::start();
    let book = reader.root.join("a.epub");
    fs::write(&book, "old").unwrap();
    assert_eq!(reader.ask("PUT", "/api/file?path=/a.epub", &[1; 50_000]).0, 409);

    let mut stream = reader.connect();
    stream
        .write_all(b"PUT /api/file?path=/a.epub&replace=1 HTTP/1.1\r\nHost: localhost\r\nContent-Length: 9\r\n\r\nhalf")
        .unwrap();
    drop(stream);
    assert_eq!(reader.ask("GET", "/api/status", b"").0, 200); // The broken upload is over.
    assert_eq!(fs::read(&book).unwrap(), b"old");
    assert_eq!(reader.shown(), 1);

    assert_eq!(reader.ask("PUT", "/api/file?path=/a.epub&replace=1", b"new").0, 200);
    assert_eq!(fs::read(&book).unwrap(), b"new");
}

#[test]
fn an_upload_brings_its_folders_with_it() {
    let reader = Reader::start();
    assert_eq!(reader.ask("PUT", "/api/file?path=/Classics/Old/a.epub", b"book").0, 200);
    assert_eq!(fs::read(reader.root.join("Classics/Old/a.epub")).unwrap(), b"book");
    assert_eq!(reader.ask("PUT", "/api/file?path=/Classics/Old/a.epub/b.epub", b"book").0, 500);
    assert_eq!(fs::read(reader.root.join("Classics/Old/a.epub")).unwrap(), b"book");
}

#[test]
fn guards_system_files_and_odd_paths() {
    let reader = Reader::start();
    fs::create_dir(reader.root.join(".crosspoint")).unwrap();
    for (method, target, status) in [
        ("GET", "/api/files?path=/.crosspoint", 403),
        ("GET", "/api/file?path=/.crosspoint/wifi.json", 403),
        ("PUT", "/api/file?path=/.crosspoint/wifi.json", 403),
        ("GET", "/api/file?path=/../secret", 400),
        ("DELETE", "/api/file?path=/", 400),
        ("GET", "/api/files", 400),
        ("GET", "/api/files?path=/missing", 404),
        ("POST", "/api/status", 405),
        ("PATCH", "/api/settings", 405),
        ("POST", "/api/settings", 400),
    ] {
        assert_eq!(reader.ask(method, target, b"").0, status, "{method} {target}");
    }
}

#[test]
fn ignores_other_sites() {
    let reader = Reader::start();
    let night_mode = || reader.host.lock().unwrap().settings[0].value.clone();
    let from = |host: &str, origin: &str| {
        let body = r#"{"nightMode":1}"#;
        let length = body.len();
        let request = format!(
            "POST /api/settings HTTP/1.1\r\nHost: {host}\r\nOrigin: {origin}\r\nContent-Length: {length}\r\n\r\n{body}"
        );
        reader.raw(request.as_bytes()).0
    };
    assert_eq!(from("192.168.4.1", "http://evil.example"), 403);
    assert_eq!(from("evil.example", "http://evil.example"), 421);
    assert_eq!(night_mode(), Value::Toggle(0));
    assert_eq!(from("192.168.4.1", "http://192.168.4.1"), 200);
    assert_eq!(night_mode(), Value::Toggle(1));
}

#[test]
fn an_iphone_may_stay_in_the_network_of_picco() {
    let reader = Reader::start();
    let check = |path: &str| {
        reader.raw(format!("GET {path} HTTP/1.1\r\nHost: captive.apple.com\r\nConnection: close\r\n\r\n").as_bytes())
    };
    let (status, reply) = check("/hotspot-detect.html");
    assert_eq!(status, 200);
    assert!(reply.contains("<TITLE>Success</TITLE>"));
    assert_eq!(check("/").0, 421);
    // The iPhone asks this by itself. Only the app shows that somebody is there.
    assert_eq!(reader.host.lock().unwrap().questions, 0);
    assert_eq!(reader.ask("GET", "/api/status", b"").0, 200);
    assert_eq!(reader.host.lock().unwrap().questions, 1);
}

#[test]
fn nothing_happens_to_an_open_book_except_to_its_place() {
    let reader = Reader::start();
    fs::create_dir_all(reader.root.join("Books")).unwrap();
    fs::create_dir_all(reader.root.join(".crosspoint")).unwrap();
    fs::write(reader.root.join("Books/a.epub"), "old").unwrap();
    let ask = |method: &str, target: &str, body: &str| reader.ask(method, target, body.as_bytes()).0;
    let place = r#"{"chapter":3,"offset":70000,"part":0.25}"#;

    reader.host.lock().unwrap().open = "/Books/a.epub".into();
    assert_eq!(ask("DELETE", "/api/file?path=/Books/a.epub", ""), 423);
    assert_eq!(ask("DELETE", "/api/file?path=/Books&all=1", ""), 423);
    assert_eq!(ask("POST", "/api/move?from=/Books&to=/Read", ""), 423);
    assert_eq!(ask("PUT", "/api/file?path=/Books/a.epub&replace=1&id=1", "new"), 423);
    assert_eq!(fs::read(reader.root.join("Books/a.epub")).unwrap(), b"old");
    assert_eq!(ask("POST", "/api/place?path=/Books/a.epub", place), 200);
    assert_eq!(ask("PUT", "/api/file?path=/Books/b.epub", "new"), 200);

    reader.host.lock().unwrap().busy = true;
    assert_eq!(ask("POST", "/api/place?path=/Books/a.epub", place), 503);
    assert_eq!(ask("POST", "/api/settings", r#"{"nightMode":1}"#), 503);
    assert_eq!(ask("GET", "/api/settings", ""), 503);
    assert_eq!(ask("GET", "/api/status", ""), 200); // It is near all the same.
}

#[test]
fn a_book_comes_in_pieces() {
    let reader = Reader::start();
    let book: Vec<u8> = (0..100_000_u32).map(|n| (n % 251) as u8).collect();
    fs::write(reader.root.join("a.epub"), &book).unwrap();
    let piece = |query: &str| {
        let mut stream = reader.connect();
        let head = format!("GET /api/file?path=/a.epub&{query} HTTP/1.1\r\nHost: a.local\r\nConnection: close\r\n\r\n");
        stream.write_all(head.as_bytes()).unwrap();
        let mut reply = Vec::new();
        stream.read_to_end(&mut reply).unwrap();
        let body = reply.windows(4).position(|bytes| bytes == b"\r\n\r\n").unwrap() + 4;
        reply.split_off(body)
    };
    assert_eq!(piece("from=0&most=40000"), book[..40_000]);
    assert_eq!(piece("from=40000&most=40000"), book[40_000..80_000]);
    assert_eq!(piece("from=80000&most=40000"), book[80_000..]);
    assert_eq!(piece("from=100000"), b"");
    assert_eq!(reader.ask("GET", "/api/file?path=/a.epub&from=100001", b"").0, 416);
    assert_eq!(reader.ask("GET", "/api/file?path=/a.epub&from=x", b"").0, 400);
}

#[test]
fn the_reader_says_that_new_firmware_comes() {
    let reader = Reader::start();
    let receiving = || reader.host.lock().unwrap().receiving;
    assert_eq!(reader.ask("PUT", "/api/file?path=/a.epub", b"book").0, 200);
    assert!(!receiving(), "a book is no firmware");
    assert_eq!(reader.ask("PUT", "/api/part?id=1", b"firmware").0, 200);
    assert!(receiving());
    assert_eq!(reader.ask("PUT", "/api/part?id=1&from=3", b"firmware").0, 416);
    assert!(!receiving());
}

#[test]
fn an_upload_goes_on_where_it_was_cut() {
    let reader = Reader::start();
    let book: Vec<u8> = (0..100_000_u32).map(|n| (n % 251) as u8).collect();
    let size =
        |id: &str| reader.ask("GET", &format!("/api/part?id={id}"), b"").1.rsplit("\r\n").next().unwrap().to_owned();
    let cut = |id: &str, count: usize| {
        let head =
            format!("PUT /api/file?path=/a.epub&id={id} HTTP/1.1\r\nHost: localhost\r\nContent-Length: 100000\r\n\r\n");
        let mut stream = reader.connect();
        stream.write_all(&[head.as_bytes(), &book[..count]].concat()).unwrap();
    };
    assert_eq!(size("7f"), r#"{"size":0}"#);
    cut("7f", 50_000);
    let there: usize = size("7f").trim_matches(|c: char| !c.is_ascii_digit()).parse().unwrap();
    assert!(there > 0 && there <= 50_000);
    assert!(!reader.root.join("a.epub").exists());

    let from = |from: usize| format!("/api/file?path=/a.epub&id=7f&from={from}");
    assert_eq!(reader.ask("PUT", &from(there + 1), &book[there + 1..]).0, 416);
    // Safari sends nothing of a file that it has lost, and calls that a success.
    let whole = format!("{}&size={}", from(there), book.len());
    assert_eq!(reader.ask("PUT", &whole, b"").0, 416);
    assert_eq!(reader.ask("PUT", &whole, &book[there..]).0, 200);
    assert_eq!(fs::read(reader.root.join("a.epub")).unwrap(), book);
    assert_eq!(size("7f"), r#"{"size":0}"#);

    // Another book means that this one is given up.
    cut("a1", 50_000);
    assert_eq!(reader.ask("PUT", "/api/file?path=/b.epub&id=b2", b"b").0, 200);
    assert_eq!(size("a1"), r#"{"size":0}"#);
    assert_eq!(reader.ask("GET", "/api/part?id=../a", b"").0, 400);
}

#[test]
fn tells_everything_on_the_card_at_once() {
    let reader = Reader::start();
    fs::create_dir_all(reader.root.join("Fiction/Old")).unwrap();
    fs::create_dir_all(reader.root.join(".crosspoint/cache_Fiction_Old_b.epub")).unwrap();
    fs::write(reader.root.join(".crosspoint/cache_Fiction_Old_b.epub/progress.bin"), [2, 0, 1, 0, 4, 0, 9, 0, 0, 0])
        .unwrap();
    fs::write(reader.root.join("Fiction/Old/b.epub"), "book").unwrap();
    fs::write(reader.root.join("a.txt"), "text").unwrap();
    let library = || -> serde_json::Value {
        let reply = reader.ask("GET", "/api/library", b"").1;
        let chunks: Vec<_> = reply.split("\r\n\r\n").nth(1).unwrap().split("\r\n").collect();
        serde_json::from_str(&chunks.iter().skip(1).step_by(2).copied().collect::<String>()).unwrap()
    };
    let first = library();
    let mut entries = first["entries"].as_array().unwrap().clone();
    entries.sort_by_key(|entry| entry["path"].to_string());
    assert_eq!(
        serde_json::Value::from(entries),
        serde_json::json!([
            { "path": "/Fiction", "size": entries_size(&reader, "Fiction"), "folder": true, "place": null },
            { "path": "/Fiction/Old", "size": entries_size(&reader, "Fiction/Old"), "folder": true, "place": null },
            { "path": "/Fiction/Old/b.epub", "size": 4, "folder": false,
              "place": { "chapter": 2, "offset": 9, "part": 0.25 } },
            { "path": "/a.txt", "size": 4, "folder": false, "place": null },
        ])
    );

    // The name of the card stays, also when an upload clears what was left of others.
    assert_eq!(reader.ask("PUT", "/api/file?path=/c.epub&id=1", b"book").0, 200);
    assert_eq!(library()["card"], first["card"]);
    assert_eq!(first["card"].as_str().unwrap().len(), 16);
}

fn entries_size(reader: &Reader, path: &str) -> u64 {
    fs::metadata(reader.root.join(path)).unwrap().len()
}

#[test]
fn firmware_is_installed_only_when_all_of_it_is_good() {
    let reader = Reader::start();
    let send = |id: &str, bytes: &[u8]| reader.ask("PUT", &format!("/api/part?id={id}"), bytes).0;
    let install = |id: &str| reader.ask("POST", &format!("/api/update?id={id}"), b"").0;
    assert_eq!(install("1"), 404);
    assert_eq!(send("1", b"a web page"), 200);
    assert_eq!(install("1"), 400);
    assert_eq!(install("1"), 404);

    assert_eq!(send("2", b"\xe9 new"), 200);
    reader.host.lock().unwrap().busy = true;
    assert_eq!(install("2"), 503);
    reader.host.lock().unwrap().busy = false;
    assert_eq!(install("2"), 200);
    assert_eq!(reader.host.lock().unwrap().installed, b"\xe9 new");
}

#[test]
fn a_silent_connection_does_not_hold_up_others() {
    let reader = Reader::start();
    let _silent: Vec<_> = (0..8).map(|_| reader.connect()).collect();
    assert_eq!(reader.ask("GET", "/api/status", b"").0, 200);
}

#[test]
fn answers_with_https_to_a_phone_that_trusts_its_certificate() {
    let reader = Reader::start();
    let book: Vec<u8> = (0..300_000_u32).map(|n| (n % 251) as u8).collect();
    let address = format!("localhost:{}", reader.secure_port);
    let ask = |method: &str, target: &str, origin: &str, body: &[u8]| {
        let length = body.len();
        let head = format!(
            "{method} {target} HTTP/1.1\r\nHost: {address}\r\nOrigin: {origin}\r\nConnection: close\r\nContent-Length: {length}\r\n\r\n"
        );
        let mut stream = reader.secure();
        stream.write_all(&[head.as_bytes(), body].concat()).unwrap();
        let mut reply = Vec::new();
        // Without the last word of the server this is an error.
        stream.read_to_end(&mut reply).unwrap();
        reply
    };
    let own = format!("https://{address}");
    assert!(ask("PUT", "/api/file?path=/a.epub", &own, &book).starts_with(b"HTTP/1.1 200"));
    assert!(ask("GET", "/api/file?path=/a.epub", &own, b"").ends_with(&book));
    let elsewhere = format!("http://{address}");
    assert!(ask("DELETE", "/api/file?path=/a.epub", &elsewhere, b"").starts_with(b"HTTP/1.1 403"));

    let (_, status) = reader.ask("GET", "/api/status", b"");
    assert!(status.contains(&format!(r#""secure":"{own}""#)), "{status}");
}

#[test]
fn only_a_phone_in_the_network_of_picco_gets_its_password() {
    let reader = Reader::start();
    let (status, reply) = reader.ask("GET", "/paperside.mobileconfig", b"");
    assert_eq!(status, 200);
    assert!(reply.contains("Content-Type: application/x-apple-aspen-config\r\n"), "{reply}");
    assert!(reply.contains("com.apple.security.root") && !reply.contains("com.apple.wifi.managed"), "{reply}");
    assert!(reader.ask("GET", "/api/status", b"").1.contains(r#""direct":false"#));

    let network = OwnNetwork { name: "Picco & <I>".into(), password: "a&b<c>d".into() };
    reader.host.lock().unwrap().own_network = Some(network);
    let (_, with_network) = reader.ask("GET", "/paperside.mobileconfig", b"");
    assert!(with_network.contains("<key>SSID_STR</key><string>Picco &amp; &lt;I&gt;</string>"), "{with_network}");
    assert!(with_network.contains("<key>Password</key><string>a&amp;b&lt;c&gt;d</string>"), "{with_network}");
    assert!(reader.ask("GET", "/api/status", b"").1.contains(r#""direct":true"#));
    // It takes the place of the one before.
    let id = |reply: &str| reply.rsplit("<key>PayloadUUID</key>").next().map(|rest| rest[..44].to_owned());
    let first = |reply: &str| id(reply.split("<array>").next().unwrap());
    assert_eq!(first(&reply), first(&with_network));
}

#[test]
fn encrypted_connections_do_not_hold_up_others() {
    let reader = Reader::start();
    // Some never begin to agree, and some say nothing after that.
    let _mute: Vec<_> = (0..3).map(|_| TcpStream::connect(("127.0.0.1", reader.secure_port)).unwrap()).collect();
    let _silent: Vec<_> = (0..8)
        .map(|_| {
            let mut stream = reader.secure();
            while stream.conn.is_handshaking() {
                stream.conn.complete_io(&mut stream.sock).unwrap();
            }
            stream
        })
        .collect();
    assert_eq!(reader.ask("GET", "/api/status", b"").0, 200);
    let mut stream = reader.secure();
    stream.write_all(b"GET /api/status HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n").unwrap();
    let mut reply = Vec::new();
    stream.read_to_end(&mut reply).unwrap();
    assert!(reply.starts_with(b"HTTP/1.1 200"));
}

/// Reads one reply, and leaves the connection as it is.
fn read_reply(stream: &mut impl Read) -> (String, Vec<u8>) {
    let mut head = Vec::new();
    while !head.ends_with(b"\r\n\r\n") {
        let mut byte = [0];
        stream.read_exact(&mut byte).unwrap();
        head.push(byte[0]);
    }
    let head = String::from_utf8(head).unwrap();
    let length = head.split("Content-Length: ").nth(1).map_or("0", |rest| rest.split("\r\n").next().unwrap());
    let mut body = vec![0; length.parse().unwrap()];
    stream.read_exact(&mut body).unwrap();
    (head, body)
}

#[test]
fn answers_one_request_after_another_on_a_connection() {
    let reader = Reader::start();
    let mut plain = reader.connect();
    let mut secure = reader.secure();
    // The others that wait are not in the way.
    let _silent: Vec<_> = (0..3).map(|_| reader.connect()).collect();
    let streams: [&mut dyn ReadWrite; 2] = [&mut plain, &mut secure];
    for (n, mut stream) in streams.into_iter().enumerate() {
        for (method, path, body, status) in [
            ("GET", "/api/status".into(), "", 200),
            ("PUT", format!("/api/file?path=/{n}.epub"), "book", 200),
            ("GET", format!("/api/file?path=/{n}.epub"), "", 200),
            ("GET", "/nothing".into(), "", 404),
            // What it sends is not read, so nothing can follow.
            ("PUT", format!("/api/file?path=/{n}.epub"), "again", 409),
        ] {
            let length = body.len();
            let request =
                format!("{method} {path} HTTP/1.1\r\nHost: a.local\r\nContent-Length: {length}\r\n\r\n{body}");
            stream.write_all(request.as_bytes()).unwrap();
            let (head, reply) = read_reply(&mut stream);
            assert!(head.starts_with(&format!("HTTP/1.1 {status}")), "{method} {path}: {head}");
            assert_eq!(head.contains("Connection: close"), status == 409, "{head}");
            assert!(method != "GET" || !path.contains(".epub") || reply == b"book");
        }
        let mut rest = Vec::new();
        stream.read_to_end(&mut rest).unwrap();
        assert!(rest.is_empty());
    }
}

trait ReadWrite: Read + Write {}
impl<T: Read + Write> ReadWrite for T {}

#[test]
fn survives_requests_that_are_not_http() {
    let reader = Reader::start();
    for request in [
        &b"\x16\x03\x01\x02\x00\r\n\r\n"[..],
        b"GET\r\n\r\n",
        b"GET /api/files?path=%ZZ HTTP/1.1\r\n\r\n",
        &[b'a'; 9000],
    ] {
        assert_eq!(reader.raw(request).0, 400);
    }
    assert_eq!(reader.ask("GET", "/", b"").0, 200);
}

#[test]
fn keeps_an_app_from_installation_to_removal() {
    let reader = Reader::start();
    let install = |id: &str, app: &[u8]| {
        assert_eq!(reader.ask("PUT", &format!("/api/apps?id={id}"), app).0, 200);
        reader.ask("POST", &format!("/api/apps?id={id}"), b"")
    };
    let apps = || body(reader.ask("GET", "/api/apps", b""));
    assert_eq!(apps(), "[]");
    fs::create_dir_all(reader.root.join(".paperside")).unwrap();
    assert_eq!(install("a1", b"notes Notes 0.1.0").0, 200);
    let (icon, blank) = (format!("\"{}#\"", ".".repeat(31)), format!(",\"{}\"", ".".repeat(32)));
    let expected = |version: &str| {
        let icon = format!("[{icon}{}]", blank.repeat(31));
        format!(r#"[{{"icon":{icon},"id":"notes","name":"Notes","texts":true,"version":"{version}"}}]"#)
    };
    assert_eq!(apps(), expected("0.1.0"));

    // A newer one comes in its place, and a broken one changes nothing.
    assert_eq!(install("a2", b"notes Notes 0.2.0").0, 200);
    assert_eq!(install("a3", b"a book").0, 400);
    assert_eq!(reader.ask("POST", "/api/apps?id=a3", b"").0, 404);
    assert_eq!(apps(), expected("0.2.0"));

    // What it kept goes with it.
    assert_eq!(reader.ask("PUT", "/api/text?app=notes&name=a.txt", b"A").0, 200);
    assert_eq!(reader.ask("DELETE", "/api/apps?app=notes", b"").0, 200);
    assert_eq!(apps(), "[]");
    assert_eq!(fs::read_dir(reader.root.join(".paperside/apps")).unwrap().count(), 0);
    assert_eq!(reader.ask("DELETE", "/api/apps?app=notes", b"").0, 404);
}

#[test]
fn shares_the_texts_of_an_app_and_loses_none() {
    let reader = Reader::start();
    let apps = reader.root.join(".paperside/apps");
    fs::create_dir_all(&apps).unwrap();
    fs::write(apps.join("notes.wasm"), "notes Notes 0.1.0").unwrap();
    fs::write(apps.join("clock.wasm"), "clock Clock 0.1.0").unwrap();
    let text = "/api/text?app=notes&name=Liste%20%C3%A9.txt";
    let list = || body(reader.ask("GET", "/api/texts?app=notes", b""));
    assert_eq!(list(), r#"{"gone":[],"texts":[]}"#);

    let tag = |reply: (u16, String)| {
        assert_eq!(reply.0, 200, "{}", reply.1);
        reply.1.split("\"tag\":\"").nth(1).unwrap()[..16].to_owned()
    };
    let first = tag(reader.ask("PUT", text, "Milk".as_bytes()));
    assert_eq!(list(), format!(r#"{{"gone":[],"texts":[{{"name":"Liste é.txt","tag":"{first}"}}]}}"#));
    assert_eq!(body(reader.ask("GET", text, b"")), "Milk");

    // Who does not know the text that is there cannot write over it, or delete it.
    assert_eq!(reader.ask("PUT", text, b"Bread").0, 409);
    assert_eq!(reader.ask("DELETE", text, b"").0, 409);
    fs::write(apps.join("notes/Liste é.txt"), "Milk, by Picco").unwrap();
    assert_eq!(reader.ask("PUT", &format!("{text}&tag={first}"), b"Bread").0, 409);
    assert_eq!(body(reader.ask("GET", text, b"")), "Milk, by Picco");
    let second = tag(reader.ask("GET", "/api/texts?app=notes", b""));
    let third = tag(reader.ask("PUT", &format!("{text}&tag={second}"), b""));
    assert_eq!(body(reader.ask("GET", text, b"")), "");
    assert_eq!(reader.ask("DELETE", &format!("{text}&tag={third}"), b"").0, 200);
    assert_eq!(reader.ask("DELETE", text, b"").0, 200, "it is already gone");
    assert_eq!(list(), r#"{"gone":["Liste é.txt"],"texts":[]}"#);
    assert_eq!(reader.host.lock().unwrap().texts, ["notes/Liste é.txt"; 3]);
    tag(reader.ask("PUT", text, b"Back"));
    assert!(list().starts_with(r#"{"gone":[],"#), "{}", list());

    for name in ["..%2Fnotes.txt", ".new", ".a.txt", "a.wasm", "a%5Cb.txt", "", "a%0A.txt"] {
        assert_eq!(reader.ask("PUT", &format!("/api/text?app=notes&name={name}"), b"A").0, 400, "{name}");
    }
    assert_eq!(reader.ask("PUT", "/api/text?app=notes&name=a.txt", b"\xff").0, 400);
    assert_eq!(reader.ask("PUT", "/api/text?app=clock&name=a.txt", b"A").0, 400);
    assert_eq!(reader.ask("GET", "/api/texts?app=..", b"").0, 404);
}

fn body(reply: (u16, String)) -> String {
    assert_eq!(reply.0, 200, "{}", reply.1);
    reply.1.split_once("\r\n\r\n").unwrap().1.into()
}
