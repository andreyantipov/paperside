use paperside_runtime::manifest::Manifest;
use paperside_ui::canvas::Image;
use serde_json::{Value, json};

/// A program with a long section before ours, whose length takes two bytes.
fn app(manifest: &Value) -> Vec<u8> {
    let mut wasm = b"\0asm\x01\0\0\0".to_vec();
    for (name, content) in [("other", vec![b' '; 300]), ("paperside", manifest.to_string().into_bytes())] {
        let length = 1 + name.len() + content.len();
        wasm.extend([0, length as u8 & 0x7f | 0x80, (length >> 7) as u8, name.len() as u8]);
        wasm.extend(name.as_bytes());
        wasm.extend(content);
    }
    wasm
}

fn notes() -> Value {
    let mut icon = vec![".".repeat(32); 32];
    icon[1] = format!("#{}#", ".".repeat(30));
    json!({ "id": "notes", "name": "Notes", "version": "0.1.0", "icon": icon, "actions": ["Latest"], "texts": true })
}

#[test]
fn is_read_from_the_file_of_the_app() {
    let manifest = Manifest::of(&app(&notes())).unwrap();
    assert_eq!((&*manifest.id, &*manifest.name, &*manifest.version), ("notes", "Notes", "0.1.0"));
    assert!(manifest.has_texts && !manifest.shows_today);
    assert_eq!(manifest.actions, ["Latest"]);
    assert!(matches!(manifest.icon, Image::Picture(rows) if rows[..3] == [0, 0x8000_0001, 0]));
    assert_eq!(json!(manifest.icon.rows()), notes()["icon"]);
}

#[test]
fn an_icon_can_fill_its_plate() {
    let mut manifest = notes();
    manifest["icon"] = json!(vec!["#".repeat(39); 39]);
    let icon = Manifest::of(&app(&manifest)).unwrap().icon;
    assert!(matches!(icon, Image::Face(rows) if rows[38] == (1 << 39) - 1));
    assert_eq!(json!(icon.rows()), manifest["icon"]);
}

#[test]
fn is_refused_if_anything_is_wrong_with_it() {
    for (name, value) in [
        ("id", json!("../notes")),
        ("id", json!("")),
        ("id", json!("Notes")),
        ("name", json!("A name that is too long")),
        ("name", json!("No\ntes")),
        ("version", json!(1)),
        ("actions", json!("Latest")),
        ("actions", json!(["1", "2", "3", "4"])),
        ("texts", json!("yes")),
        ("today", json!(1)),
        ("icon", json!(["#"])),
        ("icon", json!(vec!["#".repeat(32); 39])),
        ("icon", Value::Null),
    ] {
        let mut manifest = notes();
        manifest[name] = value;
        assert_eq!(Manifest::of(&app(&manifest)), None, "{name}");
    }
    let wasm = app(&notes());
    for length in 0..wasm.len() {
        assert_eq!(Manifest::of(&wasm[..length]), None, "{length}");
    }
    assert_eq!(Manifest::of(b"PK\x03\x04 a book"), None);
}
