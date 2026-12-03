use serde::{Deserialize, Serialize};

/// The four seasons, by the meteorological calendar of the northern
/// hemisphere: winter is December to February.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Season {
    Spring,
    Summer,
    Autumn,
    Winter,
}

/// A date's month of the year, 1 to 12, for [`Season::of`].
pub trait MonthOfYear {
    fn month_of_year(&self) -> u32;
}

impl Season {
    pub const ALL: [Season; 4] = [
        Season::Spring,
        Season::Summer,
        Season::Autumn,
        Season::Winter,
    ];

    /// The season `date` falls in.
    pub fn of(date: impl MonthOfYear) -> Season {
        Season::of_month(date.month_of_year())
    }

    /// The season of `month`, 1 to 12.
    pub fn of_month(month: u32) -> Season {
        match month {
            3..=5 => Season::Spring,
            6..=8 => Season::Summer,
            9..=11 => Season::Autumn,
            _ => Season::Winter,
        }
    }

    /// "spring", "summer", "autumn", "winter".
    pub fn name(self) -> &'static str {
        match self {
            Season::Spring => "spring",
            Season::Summer => "summer",
            Season::Autumn => "autumn",
            Season::Winter => "winter",
        }
    }
}
