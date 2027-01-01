use crate::canvas::{Canvas, Style};

/// More letters never fit on a page, and measuring them would take long.
const MOST: usize = 4000;

/// How many bytes from the start of a text fit into this height, up to the end of a word. A word that is higher than that
/// by itself does not fit.
pub fn fit(canvas: &mut dyn Canvas, text: &str, style: Style, width: i16, height: i16) -> usize {
    let style = style.lines(u8::MAX);
    let end = text.char_indices().nth(MOST).map_or(text.len(), |(at, _)| at);
    if end == text.len() && canvas.text_height(text, style, width) <= height {
        return end;
    }
    let ends: Vec<usize> = text[..end].match_indices(' ').map(|(at, _)| at).collect();
    let count = ends.partition_point(|end| canvas.text_height(&text[..*end], style, width) <= height);
    count.checked_sub(1).map_or(0, |last| ends[last])
}
