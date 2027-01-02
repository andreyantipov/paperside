//! Picco on this computer, for the tests of the app: the same link and the same answers, with a folder for its card.

#[path = "../../link/tests/support/mod.rs"]
mod computer;
#[path = "../tests/support/mod.rs"]
mod support;

use std::path::Path;
use std::time::Duration;
use std::{env, fs};

use paperside_link::{Link, keys};
use paperside_webserver::answer;
use support::socket::Listener;

const USAGE: &str = "usage: app <folder for the card> <folder for its keys> <port of the link> <port of the tests>";

/// Prints the address in its code, and another one after each phone.
fn main() {
    let mut arguments = env::args().skip(1);
    let mut next = || arguments.next().expect(USAGE);
    let (card, keys, port, own) = (next(), next(), next(), next());
    fs::create_dir_all(&card).expect("the folder cannot be created");
    let mut host = support::Folder::new(card.into());
    let mut computer = computer::Computer::new(Path::new(&keys)).expect("the keys cannot be made");
    let mut link = Link::bind(format!("127.0.0.1:{port}")).expect("the port is taken");
    let listener = Listener::bind(&format!("127.0.0.1:{own}")).expect("the port is taken");
    let mut shown = String::new();
    loop {
        let address = keys::address(&mut computer).expect("there is a certificate");
        if address != shown {
            println!("{address}");
            shown = address;
        }
        if let Some(mut talk) = link.listen(Duration::from_millis(20), &mut computer)
            && answer(&mut talk, &mut host).is_ok()
        {
            talk.end();
        }
        if let Some(mut socket) = listener.accept() {
            let _ = answer(&mut socket, &mut host);
        }
    }
}
