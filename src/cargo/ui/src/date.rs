//! Days of the calendar that the whole world shares, and what an app with a date needs of them.

/// A day, such as 31 January 2027.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Date {
    pub year: u16,
    /// From 1, as people count them.
    pub month: u8,
    pub day: u8,
}

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

impl Date {
    /// From `20270131`, with anything after it.
    pub fn parse(text: &str) -> Option<Self> {
        let number = |from: usize, to: usize| {
            let digits = text.get(from..to)?;
            digits.bytes().all(|digit| digit.is_ascii_digit()).then(|| digits.parse::<u16>().ok())?
        };
        let (year, month, day) = (number(0, 4)?, number(4, 6)? as u8, number(6, 8)? as u8);
        let first = Self { year, month, day: 1 };
        ((1..=12).contains(&month) && (1..=first.days()).contains(&day)).then_some(Self { day, ..first })
    }

    /// As `parse` reads it.
    pub fn text(self) -> String {
        format!("{:04}{:02}{:02}", self.year, self.month, self.day)
    }

    /// The name of its month.
    pub const fn month_name(self) -> &'static str {
        MONTHS[(self.month as usize + 11) % 12]
    }

    /// How many days its month has.
    pub const fn days(self) -> u8 {
        let year = self.year;
        let is_leap = year.is_multiple_of(4) && !year.is_multiple_of(100) || year.is_multiple_of(400);
        match self.month {
            2 if is_leap => 29,
            2 => 28,
            4 | 6 | 9 | 11 => 30,
            _ => 31,
        }
    }

    /// From Monday, which is 0. By Sakamoto.
    pub fn weekday(self) -> u8 {
        const SHIFT: [u32; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
        let month = usize::from(self.month + 11) % 12;
        let year = u32::from(self.year) - u32::from(month < 2);
        let from_sunday = (year + year / 4 - year / 100 + year / 400 + SHIFT[month] + u32::from(self.day)) % 7;
        ((from_sunday + 6) % 7) as u8
    }

    /// The first day of the next month, or of the one before.
    #[must_use]
    pub const fn turn(self, forward: bool) -> Self {
        let (year, month) = match (forward, self.month) {
            (true, 12) => (self.year + 1, 1),
            (true, month) => (self.year, month + 1),
            (false, 1) => (self.year - 1, 12),
            (false, month) => (self.year, month - 1),
        };
        Self { year, month, day: 1 }
    }
}
