//! Turns the tokens that Picco shares with the iPhone app into constants, in pixels of its screen.

use std::fmt::Write;
use std::{env, fs, path::Path};

use serde_json::Value;

const TOKENS: &str = "../../packages/libs/tokens/tokens.json";
/// The tokens are in points of the iPhone.
const PIXELS: f64 = 1.5;

fn main() {
    println!("cargo:rerun-if-changed={TOKENS}");
    let tokens: Value = serde_json::from_str(&fs::read_to_string(TOKENS).expect(TOKENS)).expect(TOKENS);
    let mut code = String::new();
    for (group, kind) in [("spacing", "i16"), ("sizes", "i16"), ("radii", "u8")] {
        writeln!(code, "pub mod {group} {{").unwrap();
        for (name, points) in tokens[group].as_object().expect(group) {
            let pixels = points.as_f64().expect(name) * PIXELS;
            assert!(pixels.fract() == 0.0, "{group}.{name}: {points} points are not whole pixels on Picco");
            writeln!(code, "    pub const {}: {kind} = {pixels};", constant(name)).unwrap();
        }
        writeln!(code, "}}").unwrap();
    }
    fs::write(Path::new(&env::var("OUT_DIR").unwrap()).join("tokens.rs"), code).unwrap();
}

/// `tabBar` becomes `TAB_BAR`.
fn constant(name: &str) -> String {
    let mut constant = String::new();
    for letter in name.chars() {
        if letter.is_uppercase() {
            constant.push('_');
        }
        constant.push(letter.to_ascii_uppercase());
    }
    constant
}
