//! The files of the iPhone app, built into the server. `tools/app.ts` makes them.

pub struct Asset {
    pub path: &'static str,
    pub kind: &'static str,
    pub gzip: bool,
    pub bytes: &'static [u8],
    pub tag: u64,
}

const fn asset(path: &'static str, kind: &'static str, bytes: &'static [u8]) -> Asset {
    // FNV-1a, so that a new firmware is never shown from the phone's cache.
    let mut tag = 0xcbf2_9ce4_8422_2325_u64;
    let mut at = 0;
    while at < bytes.len() {
        tag = (tag ^ bytes[at] as u64).wrapping_mul(0x100_0000_01b3);
        at += 1;
    }
    Asset { path, kind, gzip: !matches!(kind.as_bytes(), b"image/png"), bytes, tag }
}

macro_rules! app {
    ($path:literal, $kind:literal, $file:literal) => {
        asset($path, $kind, include_bytes!(concat!(env!("PAPERSIDE_APP"), "/", $file)))
    };
}

pub static ASSETS: [Asset; 5] = [
    app!("/", "text/html; charset=utf-8", "index.html.gz"),
    app!("/app.css", "text/css; charset=utf-8", "app.css.gz"),
    app!("/app.js", "text/javascript; charset=utf-8", "app.js.gz"),
    app!("/manifest.webmanifest", "application/manifest+json", "manifest.webmanifest.gz"),
    app!("/icon.png", "image/png", "icon.png"),
];
