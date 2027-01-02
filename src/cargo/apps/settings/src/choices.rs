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
    /// Whether the clock follows the summer.
    Summer = 11,
    Hours = 12,
    /// The clock is in the status bar.
    InBar = 13,
}

/// What only Picco knows the choices of, and there can be many.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Long {
    Font = 0,
    Zone = 1,
}

impl Long {
    pub const fn title(self) -> &'static str {
        match self {
            Self::Font => "Font",
            Self::Zone => "Time Zone",
        }
    }
}

/// What needs the radio for itself, and has a screen of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Place {
    Wifi = 0,
    Remote = 1,
    Update = 2,
}

/// Off and on, for what is either one or the other.
pub const SWITCH: [&str; 2] = ["Off", "On"];

impl Setting {
    pub const ALL: [Self; 14] = [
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
        Self::Summer,
        Self::Hours,
        Self::InBar,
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
            Self::Summer => "Summer Time",
            Self::Hours => "24 Hours",
            Self::InBar => "Show Clock",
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
            Self::Summer => &["Auto", "On", "Off"],
            Self::LightOnWake | Self::Hyphens | Self::BookStyle | Self::Pictures | Self::Hours | Self::InBar => &SWITCH,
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
    /// A group with a long list above it. Without that there is no such page.
    Under(Long, &'static [Setting]),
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
        Leads::Under(Long::Font, &[Setting::Alignment, Setting::Hyphens, Setting::BookStyle, Setting::Pictures]),
    ),
    ("Keys", Icon::Keys, Leads::Group(&[Setting::PageKeys, Setting::SlideSwitch, Setting::PowerKey])),
    ("Wi-Fi", Icon::Wifi, Leads::Place(Place::Wifi)),
    ("Remote", Icon::Bluetooth, Leads::Place(Place::Remote)),
    ("Clock", Icon::Clock, Leads::Under(Long::Zone, &[Setting::Summer, Setting::Hours, Setting::InBar])),
    ("Software Update", Icon::Update, Leads::Place(Place::Update)),
    ("About", Icon::About, Leads::About),
];
