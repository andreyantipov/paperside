//! Runs the iPhone app on this computer, with a folder in place of the reader's card.

#[path = "../tests/support/mod.rs"]
mod support;

use std::{env, fs, thread, time::Duration};

fn main() {
    let folder = env::args().nth(1).expect("usage: app <folder>");
    fs::create_dir_all(&folder).expect("the folder cannot be created");
    let mut host = support::Folder::new(folder.clone().into());
    let mut server = paperside_webserver::Server::bind("127.0.0.1:8138").expect("port 8138 is taken");
    println!("App: http://localhost:8138  Card: {folder}");
    loop {
        if !server.poll(&mut host) {
            thread::sleep(Duration::from_millis(5));
        }
        for (document, json) in host.changes.drain(..) {
            println!("{document:?}: {json}");
        }
    }
}
