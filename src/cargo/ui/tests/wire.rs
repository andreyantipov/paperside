use paperside_ui::app::{BACK, Input};
use paperside_ui::canvas::{Font, Icon, Style};

#[test]
fn everything_comes_back_as_it_was() {
    for font in [Font::Footnote, Font::Body, Font::Title, Font::Large] {
        let plain = Style::new(font);
        for style in [plain, plain.bold().lines(7), plain.centered(), plain.at_end(), plain.bold().white()] {
            assert_eq!(Style::from_wire(style.to_wire()), style);
        }
    }
    let known: Vec<_> = (0..).map_while(Icon::from_wire).collect();
    assert_eq!(known.last(), Some(&Icon::More), "an icon is missing in `Icon::ALL`");
    assert!(known.iter().enumerate().all(|(at, icon)| *icon as usize == at));
    for input in [
        Input::Tap(70_000),
        Input::Hold(3),
        Input::Action(1),
        Input::Changed,
        Input::Typed,
        Input::Next,
        Input::Previous,
        Input::Confirm,
        Input::Back,
        Input::Turn { forward: true },
        Input::Turn { forward: false },
    ] {
        let (kind, value) = input.to_wire();
        assert_eq!(Input::from_wire(kind, value), Some(input));
    }
    assert_eq!(Input::from_wire(10, 0), None);
    // The window draws it, and no app has to know of it.
    assert_eq!(Input::from_wire(0, BACK as i32), Some(Input::Back));
}
