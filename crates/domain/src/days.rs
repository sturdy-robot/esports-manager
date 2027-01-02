// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use jiff::ToSpan;

use crate::Date;

/// The day after this many days. The calendar ends with the year 9999, and no
/// day comes after that.
#[must_use]
pub fn days_later(day: Date, days: u8) -> Date {
    day.saturating_add(i32::from(days).days())
}

/// The day before this many days. The calendar begins with the year -9999, and no
/// day comes before that.
#[must_use]
pub fn days_before(day: Date, days: u8) -> Date {
    day.saturating_sub(i32::from(days).days())
}

#[cfg(test)]
mod tests {
    use super::{days_before, days_later};

    #[test]
    fn days_go_over_the_end_of_a_month_but_not_of_the_calendar() {
        let later = |day: &str, days| days_later(day.parse().unwrap(), days).to_string();
        assert_eq!(later("2027-02-27", 2), "2027-03-01");
        assert_eq!(later("2027-02-27", 0), "2027-02-27");
        assert_eq!(later("9999-12-30", 7), "9999-12-31");
        let before = |day: &str, days| days_before(day.parse().unwrap(), days).to_string();
        assert_eq!(before("2027-03-01", 2), "2027-02-27");
    }
}
