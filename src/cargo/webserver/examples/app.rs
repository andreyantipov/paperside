//! Serves the iPhone app from a folder in place of the reader's card, for `pnpm run grid`.

#[path = "../tests/support/mod.rs"]
mod support;

use std::{env, fs, thread, time::Duration};

fn main() {
    let folder = env::args().nth(1).expect("usage: app <folder> <port>");
    let port = env::args().nth(2).expect("usage: app <folder> <port>");
    fs::create_dir_all(&folder).expect("the folder cannot be created");
    let mut host = support::Folder::new(folder.clone().into());
    let mut server = paperside_webserver::Server::bind(&format!("127.0.0.1:{port}")).expect("the port is taken");
    let secure_port = server.port().unwrap() + 1000;
    server.bind_secure(&format!("127.0.0.1:{secure_port}")).expect("the port for HTTPS is taken");
    host.secure_address = Some(format!("https://localhost:{secure_port}"));
    println!("App: http://localhost:{port}  Card: {folder}");
    loop {
        if !server.poll(&mut host) {
            thread::sleep(Duration::from_millis(5));
        }
    }
}
