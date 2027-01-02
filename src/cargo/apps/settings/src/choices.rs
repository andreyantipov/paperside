//! What there is to set, and the words for it. How the device keeps it is not known here.

use paperside_ui::canvas::Icon;

/// The numbers are those of the C side.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Setting {
    /// What is on the screen while Picco sleeps.
    Sleep = 0,
    AutoSleep = 1,
    /// How often a page is drawn without traces of those before it.
    Refresh = 2,
    LightOnWake = 3,
    Alignment = 4,
    Hyphens = 5,
    BookStyle = 6,
    Pictures = 7,
    PageKeys = 8,
    SlideSwitch = 9,
    PowerKey = 10,
}

/// What is not set with a few words, and has a screen of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Place {
    Fonts = 0,
    Wifi = 1,
    Remote = 2,
    Clock = 3,
    Update = 4,
}

/// Off and on, for what is either one or the other.
pub const SWITCH: [&str; 2] = ["Off", "On"];

impl Setting {
    pub const ALL: [Self; 11] = [
        Self::Sleep,
        Self::AutoSleep,
        Self::Refresh,
        Self::LightOnWake,
        Self::Alignment,
        Self::Hyphens,
        Self::BookStyle,
        Self::Pictures,
        Self::PageKeys,
        Self::SlideSwitch,
        Self::PowerKey,
    ];

    pub const fn title(self) -> &'static str {
        match self {
            Self::Sleep => "Sleep Screen",
            Self::AutoSleep => "Auto-Sleep",
            Self::Refresh => "Full Refresh",
            Self::LightOnWake => "Light on Wake",
            Self::Alignment => "Alignment",
            Self::Hyphens => "Hyphens",
            Self::BookStyle => "Style of the Book",
            Self::Pictures => "Pictures",
            Self::PageKeys => "Page Keys",
            Self::SlideSwitch => "Slide Switch",
            Self::PowerKey => "Power Key",
        }
    }

    pub const fn choices(self) -> &'static [&'static str] {
        match self {
            Self::Sleep => &["Dark", "Light", "Cover"],
            Self::AutoSleep => &["5 min", "10 min", "15 min", "30 min", "Never"],
            Self::Refresh => &["Every Page", "5 Pages", "10 Pages", "15 Pages", "30 Pages", "Never"],
            Self::Alignment => &["Justified", "Left", "As in the Book"],
            Self::PageKeys => &["Up Is Back", "Up Is Forward", "Off"],
            Self::SlideSwitch => &["Light", "Night", "Touch"],
            Self::PowerKey => &["Nothing", "Sleep", "Next Page", "Refresh"],
            Self::LightOnWake | Self::Hyphens | Self::BookStyle | Self::Pictures => &SWITCH,
        }
    }

    pub fn is_switch(self) -> bool {
        self.choices() == SWITCH
    }
}

/// What a line of the first page leads to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Leads {
    Group(&'static [Setting]),
    /// A group with a place above it.
    Reading(Place, &'static [Setting]),
    Place(Place),
    About,
}

pub const PAGES: [(&str, Icon, Leads); 8] = [
    (
        "Display",
        Icon::Light,
        Leads::Group(&[Setting::Sleep, Setting::AutoSleep, Setting::Refresh, Setting::LightOnWake]),
    ),
    (
        "Reading",
        Icon::Books,
        Leads::Reading(Place::Fonts, &[Setting::Alignment, Setting::Hyphens, Setting::BookStyle, Setting::Pictures]),
    ),
    ("Keys", Icon::Keys, Leads::Group(&[Setting::PageKeys, Setting::SlideSwitch, Setting::PowerKey])),
    ("Wi-Fi", Icon::Wifi, Leads::Place(Place::Wifi)),
    ("Remote", Icon::Bluetooth, Leads::Place(Place::Remote)),
    ("Clock", Icon::Clock, Leads::Place(Place::Clock)),
    ("Software Update", Icon::Update, Leads::Place(Place::Update)),
    ("About", Icon::About, Leads::About),
];
