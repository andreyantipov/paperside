use crate::app::Input;
use crate::canvas::{Canvas, Rect};
use crate::presentation::alert::Alert;
use crate::presentation::menu::{Item, Menu};

/// Something that can be done.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Deed<'a> {
    pub name: &'a str,
    /// What is asked before it is done, if it is hard to take back: a title, and what comes of it.
    pub asks: Option<(&'a str, &'a str)>,
}

impl<'a> Deed<'a> {
    pub const fn new(name: &'a str) -> Self {
        Self { name, asks: None }
    }
    pub const fn asks(name: &'a str, title: &'a str, text: &'a str) -> Self {
        Self { name, asks: Some((title, text)) }
    }
}

/// What can be done with something: its menu, and then the question if there is one. While it is there nothing else can
/// be touched. What asks stands apart from the rest, at the end.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Options {
    /// The one that is asked about.
    asks: Option<usize>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    /// It is still there.
    Open(Options),
    /// It is gone, and nothing was done.
    Closed,
    /// It is gone, and this is to be done.
    Do(usize),
}

/// What a touch means. The lines follow.
const CLOSE: usize = 0;
const ITEM: usize = 1;

impl Options {
    pub fn input(self, input: Input, deeds: &[Deed<'_>]) -> Answer {
        match (input, self.asks) {
            (Input::Tap(ITEM), Some(at)) => Answer::Do(at),
            (Input::Tap(CLOSE) | Input::Back | Input::Changed, _) => Answer::Closed,
            (Input::Tap(value), None) if (ITEM..ITEM + deeds.len()).contains(&value) => {
                match deeds[value - ITEM].asks {
                    Some(_) => Answer::Open(Self { asks: Some(value - ITEM) }),
                    None => Answer::Do(value - ITEM),
                }
            }
            _ => Answer::Open(self),
        }
    }

    /// `place` is what they belong to.
    pub fn draw(self, canvas: &mut dyn Canvas, screen: Rect, place: Rect, deeds: &[Deed<'_>]) {
        if let Some(Deed { name, asks: Some((title, text)) }) = self.asks.and_then(|at| deeds.get(at)) {
            return Alert { title, text, action: (name, ITEM), cancel: CLOSE }.draw(canvas, screen);
        }
        let apart = deeds.iter().position(|deed| deed.asks.is_some());
        let item =
            |(at, deed): (usize, &Deed<'_>)| Item { apart: apart == Some(at), ..Item::new(deed.name.to_owned()) };
        let items: Vec<Item> = deeds.iter().enumerate().map(item).collect();
        Menu { items: &items, value: ITEM, close: CLOSE }.draw(canvas, screen, place);
    }
}
