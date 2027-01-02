// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use crate::Mark;

/// How well a player has played lately. The worst comes first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum PlayerForm {
    /// Nearly everything goes wrong.
    Cold,
    /// Less than expected.
    Poor,
    /// As expected.
    Steady,
    /// More than expected.
    Good,
    /// Nearly everything goes right.
    Hot,
}

impl PlayerForm {
    /// How many of the last matches count.
    pub const MATCHES: usize = 5;

    /// The form after these matches, which start with the newest one. Someone who
    /// hasn't played has none.
    #[must_use]
    pub fn after(marks: &[Mark]) -> Option<Self> {
        let recent = marks.get(..Self::MATCHES).unwrap_or(marks);
        Some(match Mark::average(recent)? {
            Mark::Terrible => Self::Cold,
            Mark::Bad => Self::Poor,
            Mark::Good => Self::Steady,
            Mark::Awesome => Self::Good,
            Mark::Excellent | Mark::Perfect => Self::Hot,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::PlayerForm;
    use crate::Mark;

    #[test]
    fn each_mark_has_a_form() {
        use PlayerForm::{Cold, Good, Hot, Poor, Steady};
        let forms = Mark::ALL.map(|mark| PlayerForm::after(&[mark]).unwrap());
        assert_eq!(forms, [Cold, Poor, Steady, Good, Hot, Hot]);
        assert_eq!(PlayerForm::after(&[]), None);
    }

    #[test]
    fn only_the_last_five_matches_count() {
        let mut marks = vec![Mark::Good; 4];
        marks.extend([Mark::Terrible, Mark::Terrible, Mark::Terrible]);
        // Four good ones and a terrible one are still good on average.
        assert_eq!(PlayerForm::after(&marks), Some(PlayerForm::Steady));
        marks.remove(0);
        assert_eq!(PlayerForm::after(&marks), Some(PlayerForm::Poor));
    }
}
