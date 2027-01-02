// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

/// How well someone did in a game, compared with what their job expects. The
/// worst comes first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Mark {
    /// Everything went wrong.
    Terrible,
    /// Less than expected.
    Bad,
    /// As expected.
    Good,
    /// More than expected.
    Awesome,
    /// One of the best of the day.
    Excellent,
    /// It hardly ever happens.
    Perfect,
}

impl Mark {
    /// Every mark, from the worst.
    pub const ALL: [Self; 6] = [
        Self::Terrible,
        Self::Bad,
        Self::Good,
        Self::Awesome,
        Self::Excellent,
        Self::Perfect,
    ];

    /// How far it is from the worst one, which is 0.
    #[must_use]
    pub const fn step(self) -> u32 {
        self as u32
    }

    /// The mark for several games together. Half a step counts as the better one.
    #[must_use]
    pub fn average(marks: &[Self]) -> Option<Self> {
        let place = |mark: &Self| Self::ALL.iter().position(|one| one == mark);
        let sum: usize = marks.iter().filter_map(place).sum();
        let count = marks.len();
        let middle = (2 * sum + count).checked_div(2 * count)?;
        Self::ALL.get(middle).copied()
    }
}

#[cfg(test)]
mod tests {
    use super::Mark;

    #[test]
    fn a_mark_has_a_distance_from_the_worst() {
        assert_eq!(Mark::ALL.map(Mark::step), [0, 1, 2, 3, 4, 5]);
    }

    #[test]
    fn several_games_have_one_mark() {
        use Mark::{Awesome, Bad, Excellent, Good, Terrible};
        assert_eq!(Mark::average(&[]), None);
        for mark in Mark::ALL {
            assert_eq!(Mark::average(&[mark]), Some(mark));
        }
        assert_eq!(Mark::average(&[Bad, Awesome]), Some(Good));
        assert_eq!(Mark::average(&[Excellent, Awesome]), Some(Excellent));
        assert_eq!(Mark::average(&[Terrible, Terrible, Bad]), Some(Terrible));
        assert_eq!(Mark::average(&[Terrible, Bad, Bad]), Some(Bad));
    }
}
