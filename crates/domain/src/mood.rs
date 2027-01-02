// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use crate::Morale;

/// How a player goes into a match.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Mood {
    /// Their morale that morning.
    pub morale: Morale,
    /// Whether the other team provoked them, so they want to win even more.
    pub is_motivated: bool,
}

impl Mood {
    /// The OVR points that motivation adds.
    const MOTIVATION: i32 = 1;

    /// The OVR points that it adds in the match.
    #[must_use]
    pub fn ovr(self) -> i32 {
        let motivation = if self.is_motivated {
            Self::MOTIVATION
        } else {
            0
        };
        self.morale.step().ovr() + motivation
    }
}

impl From<Morale> for Mood {
    fn from(morale: Morale) -> Self {
        Self {
            morale,
            is_motivated: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Mood;
    use crate::Morale;

    // spec: PRES-012
    #[test]
    fn motivation_is_one_more_point_on_top_of_morale() {
        let points = [10, 50, 90].map(|points| {
            let calm = Mood::from(Morale::new(points).unwrap());
            let motivated = Mood {
                is_motivated: true,
                ..calm
            };
            (calm.ovr(), motivated.ovr())
        });
        assert_eq!(points, [(-2, -1), (0, 1), (2, 3)]);
    }
}
