//! The band at the bottom of the screen while there is nothing to touch: Picco sleeps, gets an update or is off.

use paperside_ui::canvas::{Canvas, Font, Rect, Style};
use paperside_ui::layout::line::Line;
use paperside_ui::status::progress::Progress;
use paperside_ui::tokens::{sizes, spacing};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rest {
    /// In percent.
    Charging(u8),
    Charged,
    /// In percent.
    Updating(u8),
    /// It says how to come back.
    Off,
}

pub const HEIGHT: i16 = sizes::ROW;

pub fn draw(canvas: &mut dyn Canvas, band: Rect, rest: Rest) {
    canvas.clear(band, 0);
    Line.draw(canvas, band);
    let (title, value, done) = match rest {
        Rest::Charging(percent) => ("I'm charging", format!("{percent}%"), Some(percent)),
        Rest::Charged => ("I'm full", "100%".into(), Some(100)),
        Rest::Updating(percent) => ("Updating", format!("{percent}%"), Some(percent)),
        Rest::Off => ("I'm off", "Hold my button to wake me".into(), None),
    };
    let area = Rect { x: band.x + spacing::L, width: band.width - 2 * spacing::L, ..band };
    let style = Style::new(Font::Footnote);
    let height = canvas.text_height(title, style, area.width);
    let all = height + done.map_or(0, |_| spacing::XS + Progress::HEIGHT);
    let row = Rect { y: area.y + (area.height - all) / 2, height, ..area };
    let width = canvas.text_width(title, style.bold());
    canvas.text(Rect { width, ..row }, title, style.bold());
    let start = row.x + width + spacing::M;
    canvas.text(Rect { x: start, width: row.right() - start, ..row }, &value, style.at_end());
    if let Some(value) = done {
        let bar = Rect { y: row.bottom() + spacing::XS, height: Progress::HEIGHT, ..area };
        Progress { value }.draw(canvas, bar);
    }
}
