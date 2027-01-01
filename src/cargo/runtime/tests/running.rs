use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use paperside_runtime::{Running, Stopped};
use paperside_sdk::System;
use paperside_ui::app::Input;
use paperside_ui::testing::{Page, SCREEN};

#[derive(Clone, Default)]
struct Folder {
    files: Rc<RefCell<BTreeMap<String, Vec<u8>>>>,
    closed: Rc<RefCell<bool>>,
}

impl System for Folder {
    fn files(&mut self) -> Vec<String> {
        self.files.borrow().keys().cloned().collect()
    }
    fn read(&mut self, name: &str) -> Option<Vec<u8>> {
        self.files.borrow().get(name).cloned()
    }
    fn write(&mut self, name: &str, bytes: &[u8]) -> bool {
        self.files.borrow_mut().insert(name.into(), bytes.into());
        true
    }
    fn close(&mut self) {
        *self.closed.borrow_mut() = true;
    }
}

/// An app with this in `start`, `input` and `draw`. At 0 in its memory there is "note.txt", and at 16 a path.
fn app(start: &str, input: &str, draw: &str) -> Vec<u8> {
    wat::parse_str(format!(
        r#"(module
            (import "paperside1" "text" (func $text (param i32 i32 i32 i32 i32 i32 i32)))
            (import "paperside1" "text_width" (func $text_width (param i32 i32 i32) (result i32)))
            (import "paperside1" "read" (func $read (param i32 i32 i32 i32) (result i32)))
            (import "paperside1" "write" (func $write (param i32 i32 i32 i32) (result i32)))
            (import "paperside1" "files" (func $files (param i32 i32) (result i32)))
            (import "paperside1" "close" (func $close))
            (memory (export "memory") 1)
            (data (i32.const 0) "note.txt")
            (data (i32.const 16) "../secret")
            (func (export "start") {start})
            (func (export "input") (param i32 i32) (result i32) {input})
            (func (export "draw") (param i32 i32 i32 i32) {draw}))"#
    ))
    .unwrap()
}

const NOTHING: &str = "(i32.const 0)";

fn run(wasm: &[u8]) -> Result<(Running<Page>, Folder), Stopped> {
    let folder = Folder::default();
    Ok((Running::start(wasm, Box::new(folder.clone()))?, folder))
}

fn why<T>(result: Result<T, Stopped>) -> String {
    result.err().expect("it must be stopped").0
}

#[test]
fn draws_keeps_files_and_closes() {
    let keep = "(drop (call $write (i32.const 0) (i32.const 8) (i32.const 0) (i32.const 4)))";
    let input = "(call $close) (local.get 1)";
    let draw = "(call $text (i32.const 18) (i32.const 60) (i32.const 400) (i32.const 24)
                (i32.const 0) (i32.const 8) (i32.const 0x01000001))";
    let (mut app, folder) = run(&app(keep, input, draw)).unwrap();
    assert_eq!(folder.files.borrow()["note.txt"], b"note");
    assert_eq!(app.draw(Page::default(), SCREEN).unwrap().texts, ["note.txt"]);
    assert!(!app.input(Input::Tap(0)).unwrap());
    assert!(app.input(Input::Tap(7)).unwrap());
    assert!(*folder.closed.borrow());
}

#[test]
fn reads_as_much_as_there_is_room_for() {
    // The answer is the size of the file; what is in the memory at 100 shows how much was written.
    let input = "(drop (call $read (i32.const 0) (i32.const 8) (i32.const 100) (i32.const 2)))
                 (i32.eq (i32.load (i32.const 100)) (i32.const 0x6261))";
    let (mut app, folder) = run(&app("", input, "")).unwrap();
    assert!(!app.input(Input::Next).unwrap());
    folder.files.borrow_mut().insert("note.txt".into(), b"abcdef".into());
    assert!(app.input(Input::Next).unwrap());
}

#[test]
fn stays_in_its_folder() {
    let input = "(i32.or
        (call $write (i32.const 16) (i32.const 9) (i32.const 0) (i32.const 4))
        (i32.ne (call $read (i32.const 16) (i32.const 9) (i32.const 100) (i32.const 10)) (i32.const -1)))";
    let (mut app, folder) = run(&app("", input, "")).unwrap();
    folder.files.borrow_mut().insert("../secret".into(), b"secret".into());
    assert!(!app.input(Input::Next).unwrap());
    assert_eq!(folder.files.borrow()["../secret"], b"secret");
}

#[test]
fn stops_one_that_does_not_come_back() {
    assert!(why(run(&app("(loop (br 0))", NOTHING, ""))).contains("fuel"));
    let (mut app, _) = run(&app("", "(loop (br 0)) (i32.const 0)", "(loop (br 0))")).unwrap();
    assert!(why(app.input(Input::Next)).contains("fuel"));
    assert!(why(app.draw(Page::default(), SCREEN)).contains("fuel"));
}

#[test]
fn stops_one_that_takes_too_much() {
    why(run(&app("(drop (memory.grow (i32.const 16)))", NOTHING, "")));
    run(&app("(drop (memory.grow (i32.const 15)))", NOTHING, "")).unwrap();
    for (at, length) in [("65530", "10"), ("-1", "1"), ("0", "-1"), ("0", "20000")] {
        let draw = format!("(drop (call $text_width (i32.const {at}) (i32.const {length}) (i32.const 0)))");
        let (mut app, _) = run(&app("", NOTHING, &draw)).unwrap();
        assert!(why(app.draw(Page::default(), SCREEN)).contains("the app passes"), "{at} {length}");
    }
    let input = "(call $files (i32.const 65530) (i32.const 10))";
    let (mut app, folder) = run(&app("", input, "")).unwrap();
    folder.files.borrow_mut().insert("long enough".into(), Vec::new());
    why(app.input(Input::Next));
}

#[test]
fn stops_one_that_draws_when_it_should_not() {
    let start = "(drop (call $text_width (i32.const 0) (i32.const 1) (i32.const 0)))";
    assert!(why(run(&app(start, NOTHING, ""))).contains("not asked"));
}

#[test]
fn starts_only_what_it_knows() {
    why(run(b"not an app"));
    why(run(&wat::parse_str("(module)").unwrap()));
    let other = r#"(module (import "paperside2" "close" (func)) (func (export "start")))"#;
    assert!(why(run(&wat::parse_str(other).unwrap())).contains("paperside2"));
}
