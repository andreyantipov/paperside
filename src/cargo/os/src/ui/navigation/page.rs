use crate::canvas::Rect;
use crate::tokens::spacing;

/// The part of a screen inside its margins.
pub const fn page(screen: Rect) -> Rect {
    screen.inset(spacing::L)
}
