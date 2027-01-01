use paperside_ui::app::App;
use paperside_ui::canvas::{Canvas, Font, Icon, Rect, Style};
use paperside_ui::navigation::dock::Dock;
use paperside_ui::testing::{MOST, Page};

#[test]
fn a_bad_grid_is_found() {
    let found = |draw: fn(&mut Page)| {
        let mut page = Page::default();
        draw(&mut page);
        page.problems().join("\n")
    };
    assert_eq!(found(|page| page.touchable(Rect::new(24, 72, 99, 96), 0)), "");
    assert!(found(|page| page.stroke(Rect::new(10, 72, 99, 96), 1, 0)).contains("outside"));
    assert!(found(|page| page.touchable(Rect::new(24, 72, 99, 40), 0)).contains("finger"));
    assert!(
        found(|page| {
            page.text(Rect::new(24, 72, 200, 24), "One", Style::new(Font::Body));
            page.text(Rect::new(24, 88, 200, 24), "Two", Style::new(Font::Body));
        })
        .contains("on top")
    );
    assert!(
        found(|page| {
            page.text(Rect::new(24, 72, 200, 24), "One", Style::new(Font::Body));
            page.text(Rect::new(27, 98, 200, 24), "Two", Style::new(Font::Body));
        })
        .contains("almost in line")
    );
    assert!(
        found(|page| {
            for x in [24, 135, 252] {
                page.touchable(Rect::new(x, 72, 99, 96), 0);
            }
        })
        .contains("uneven")
    );
    assert!(
        found(|page| {
            for at in 0..=MOST as i16 {
                page.touchable(Rect::new(24, 72 + 72 * (at % 9), 432, 72), 0);
            }
        })
        .contains("places to touch")
    );
}

#[test]
fn a_dock_has_room_for_one_to_five_apps() {
    for count in 1..=Dock::MOST {
        let mut page = Page::default();
        let icons = [Icon::Books, Icon::Sync, Icon::Settings, Icon::List, Icon::Night];
        let apps = icons.map(|icon| App::built_in("app", "App", icon));
        let area = Rect::new(24, 698, 432, Dock::HEIGHT);
        Dock { apps: &apps[..count], value: Some(0), focus: Some(0) }.draw(&mut page, area);
        assert_eq!(page.touch.len(), count);
        assert_eq!(page.problems(), [""; 0]);
    }
}
