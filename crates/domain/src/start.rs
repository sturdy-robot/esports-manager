// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use jiff::civil::Date;

/// The two days on which a career can begin.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StartDates {
    season: Date,
    roster: Date,
}

impl StartDates {
    /// Makes the dates, or nothing if the roster doesn't come first.
    #[must_use]
    pub fn new(season: Date, roster: Date) -> Option<Self> {
        (roster < season).then_some(Self { season, roster })
    }

    /// The day for those who want to play soon, just before the first match.
    #[must_use]
    pub const fn season(self) -> Date {
        self.season
    }

    /// The day the transfer window opens, for those who want to build a roster.
    #[must_use]
    pub const fn roster(self) -> Date {
        self.roster
    }
}

#[cfg(test)]
mod tests {
    use jiff::civil::date;

    use super::StartDates;

    #[test]
    fn the_roster_comes_before_the_season() {
        let (november, january) = (date(2026, 11, 16), date(2027, 1, 4));
        let dates = StartDates::new(january, november).unwrap();
        assert_eq!((dates.season(), dates.roster()), (january, november));
        assert_eq!(StartDates::new(november, january), None);
        assert_eq!(StartDates::new(january, january), None);
    }
}
