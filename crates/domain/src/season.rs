// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use jiff::ToSpan;
use jiff::civil::Date;

/// The first season of a career. The next one is 2.
pub const FIRST_SEASON: u16 = 1;

/// The calendar ends with it.
const LAST_YEAR: u16 = 9999;

const DAYS_IN_A_WEEK: i32 = 7;
/// The shortest season has this many weeks. Some have one more.
const LEAST_WEEKS: i32 = 52;

/// When each season of a career begins. It knows only the first one, because
/// every later season repeats its calendar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Seasons {
    first: Date,
}

impl Seasons {
    /// The first season begins on this day.
    #[must_use]
    pub const fn new(first: Date) -> Self {
        Self { first }
    }

    /// The day on which the first season begins.
    #[must_use]
    pub const fn first(self) -> Date {
        self.first
    }

    /// How many weeks after the first season this one begins. It is the number
    /// that comes closest to the same date, so the days of the week stay.
    #[must_use]
    pub fn weeks_to(self, season: u16) -> i32 {
        let years = season.saturating_sub(FIRST_SEASON).min(LAST_YEAR);
        let years = i32::from(years);
        let same_date = self.first.saturating_add(years.years());
        let days = self.first.duration_until(same_date).as_hours() / 24;
        let days = i32::try_from(days).unwrap_or_default();
        (days + DAYS_IN_A_WEEK / 2) / DAYS_IN_A_WEEK
    }

    /// The day on which a season begins.
    #[must_use]
    pub fn starts(self, season: u16) -> Date {
        weeks_later(self.first, self.weeks_to(season))
    }

    /// The season of a day. A career can begin before its first season does.
    #[must_use]
    pub fn on(self, day: Date) -> u16 {
        let years = day.year().saturating_sub(self.first.year());
        let years = u16::try_from(years).unwrap_or(0);
        // A season can begin a few days before the same date, even in the last
        // days of a year.
        let latest = FIRST_SEASON + years + 1;
        let mut seasons = (FIRST_SEASON..=latest).rev();
        let begun = seasons.find(|season| self.starts(*season) <= day);
        begun.unwrap_or(FIRST_SEASON)
    }

    /// The first and the last day that the matches of the first season can have.
    /// Any later, and they could meet those of the second one.
    #[must_use]
    pub fn first_days(self) -> (Date, Date) {
        let next = weeks_later(self.first, LEAST_WEEKS);
        (self.first, next.saturating_sub(1.day()))
    }
}

/// The same day of the week, this many weeks later. The calendar ends with the
/// year 9999.
pub(crate) fn weeks_later(day: Date, weeks: i32) -> Date {
    day.saturating_add((weeks * DAYS_IN_A_WEEK).days())
}

#[cfg(test)]
mod tests {
    use jiff::civil::{Date, date};

    use super::{FIRST_SEASON, Seasons};

    fn starts(first: Date, season: u16) -> String {
        Seasons::new(first).starts(season).to_string()
    }

    // spec: COMP-009
    #[test]
    fn a_season_starts_close_to_the_same_date() {
        let first = date(2027, 1, 16);
        let all: Vec<String> = (1..=4).map(|season| starts(first, season)).collect();
        assert_eq!(
            all,
            ["2027-01-16", "2028-01-15", "2029-01-13", "2030-01-19"]
        );
        let weeks = (1..=4).map(|season| Seasons::new(first).weeks_to(season));
        assert_eq!(weeks.collect::<Vec<_>>(), [0, 52, 104, 157]);
    }

    #[test]
    fn small_differences_never_add_up() {
        // The second one has no 29 February in most years.
        let firsts = [
            (date(2027, 1, 4), 4),
            (date(2028, 2, 29), 28),
            (date(2026, 12, 30), 30),
        ];
        for (first, day) in firsts {
            for season in 1..200 {
                let years = i16::try_from(season - 1).unwrap();
                let same = date(first.year() + years, first.month(), day);
                let start = Seasons::new(first).starts(season);
                let days = start.duration_since(same).as_hours() / 24;
                assert!(days.abs() <= 4, "{start} {same}");
                assert_eq!(start.weekday(), first.weekday());
            }
        }
    }

    #[test]
    fn every_day_has_its_season() {
        for first in [date(2027, 1, 4), date(2026, 12, 30), date(2027, 1, 1)] {
            let seasons = Seasons::new(first);
            for season in FIRST_SEASON..40 {
                let start = seasons.starts(season);
                assert_eq!(seasons.on(start), season, "{start}");
                let before = start.yesterday().unwrap();
                assert_eq!(seasons.on(before), (season - 1).max(FIRST_SEASON));
            }
        }
        let seasons = Seasons::new(date(2027, 1, 4));
        assert_eq!(seasons.on(date(2026, 11, 16)), FIRST_SEASON);
        assert_eq!(seasons.on(date(2020, 1, 1)), FIRST_SEASON);
    }

    #[test]
    fn the_first_season_has_fifty_two_weeks() {
        let days = Seasons::new(date(2027, 1, 4)).first_days();
        assert_eq!(days, (date(2027, 1, 4), date(2028, 1, 2)));
        // No season starts any earlier after the one before.
        for first in [date(2027, 1, 4), date(2028, 2, 29)] {
            let seasons = Seasons::new(first);
            for season in 1..200 {
                let weeks = seasons.weeks_to(season + 1) - seasons.weeks_to(season);
                assert!([52, 53].contains(&weeks), "{season}");
            }
        }
    }

    #[test]
    fn the_calendar_ends_before_the_seasons_do() {
        let seasons = Seasons::new(date(2027, 1, 4));
        assert_eq!(seasons.starts(u16::MAX).year(), 9999);
        assert!(seasons.on(Date::MAX) > 7900);
    }
}
