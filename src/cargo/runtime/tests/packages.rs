//! The apps that come with Picco say the same of themselves as any other one.

use paperside_runtime::manifest::Manifest;
use paperside_ui::testing::problems_of_icon;

#[test]
fn each_one_has_a_name_and_an_icon_that_fills_its_plate() {
    for (package, id) in
        [(books_app::PACKAGE, "books"), (sync_app::PACKAGE, "sync"), (settings_app::PACKAGE, "settings")]
    {
        let manifest = Manifest::of_package(&package, "1.2.3").unwrap();
        assert_eq!((&*manifest.id, &*manifest.version), (id, "1.2.3"));
        assert_eq!(problems_of_icon(package.icon), [""; 0], "{id}");
    }
}

#[test]
fn an_icon_in_a_frame_of_its_own_is_found() {
    let mut rows = vec![".".repeat(39); 39];
    for row in &mut rows[10..29] {
        *row = format!("{0}{1}{0}", ".".repeat(10), "#".repeat(19));
    }
    assert!(!problems_of_icon(&rows.join("\n")).is_empty());
    assert!(!problems_of_icon(&["#".repeat(32)].join("\n")).is_empty());
}
