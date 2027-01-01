use crate::canvas::{Canvas, Font, Rect, Style};
use crate::layout::cover::Cover;
use crate::tokens::{sizes, spacing};

/// A book in a list, as the app shows it: its cover, its title above its author, and how much of it is read. A lower row
/// has room for its title only.
pub struct BookRow<'a> {
    pub title: &'a str,
    pub author: &'a str,
    /// In percent.
    pub progress: Option<u8>,
    pub image: Option<&'a str>,
    /// The place of the cover in the cache of images.
    pub slot: usize,
    pub focus: bool,
}

impl BookRow<'_> {
    pub const HEIGHT: i16 = 12 * spacing::XS;
    pub const LOW_HEIGHT: i16 = sizes::FIELD;
    /// Room for "100%".
    const DETAIL: i16 = sizes::FIELD;

    pub fn draw(&self, canvas: &mut dyn Canvas, area: Rect) {
        let &Self { image, slot, focus, .. } = self;
        let (body, footnote) = (Style::new(Font::Body), Style::new(Font::Footnote));
        let end = self.progress.map_or(0, |_| Self::DETAIL + spacing::S);
        if area.height < Self::HEIGHT {
            let style = if focus { body.bold() } else { body };
            let width = area.width - end;
            let height = canvas.text_height(self.title, style, width);
            canvas.text(Rect::new(area.x, area.y + (area.height - height) / 2, width, height), self.title, style);
        } else {
            let cover = Rect { width: Cover::width(area.height), ..area };
            // There is no room for a title in it, and it stands beside.
            Cover { title: "", image, slot, focus }.draw(canvas, cover);
            let left = cover.right() + spacing::M;
            let width = area.right() - left - end;
            let title = canvas.text_height(self.title, body, width);
            let author = if self.author.is_empty() { 0 } else { canvas.text_height(self.author, footnote, width) };
            let y = canvas.paragraph(left, area.y + (area.height - title - author) / 2, width, self.title, body);
            if author > 0 {
                canvas.paragraph(left, y, width, self.author, footnote);
            }
        }
        if let Some(value) = self.progress {
            let value = format!("{value}%");
            let style = footnote.at_end();
            let height = canvas.text_height(&value, style, Self::DETAIL);
            let y = area.y + (area.height - height) / 2;
            canvas.text(Rect::new(area.right() - Self::DETAIL, y, Self::DETAIL, height), &value, style);
        }
    }
}
