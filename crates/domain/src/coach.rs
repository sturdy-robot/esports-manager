// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::BTreeSet;

use crate::{About, Country, Id, Kind, Name, Pronouns};

/// Marks the id of a coach's background.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum BackgroundKind {}

impl Kind for BackgroundKind {
    const NAME: &'static str = "background";
}

/// Names a background, such as `background:analyst`.
pub type BackgroundId = Id<BackgroundKind>;

/// What a coach did before their first job.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Background {
    /// What people call it.
    pub name: Name,
    /// What it means for a new coach.
    pub about: About,
    /// What it changes in a career.
    pub effects: BTreeSet<Effect>,
}

/// Something small that a background changes. The good ones come first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Effect {
    /// The OVR ranges of other teams are narrow, as in [`crate::Estimate::close`].
    CloseRivalRanges,
    /// So are those of players from solo queue.
    CloseSoloQueueRanges,
    /// The players trust the coach a little more at first.
    MoreTrust,
    /// The first 1on1s go a little better.
    BetterFirstTalks,
    /// Team talks work a little better.
    BetterTeamTalks,
    /// The board's mood drops more slowly after losses.
    PatientBoard,
    /// The team gains some fans when the coach joins.
    GainFans,
    /// The players trust the coach a little less at first.
    LessTrust,
    /// Only players over 25 do.
    LessTrustFromVeterans,
    /// Fewer teams offer the coach a job at first.
    FewerOffers,
    /// The news is harsher after bad results.
    HarsherNews,
    /// The board's mood drops faster after losses.
    ImpatientBoard,
    /// Losing streaks cost the team more fans.
    LoseFans,
}

impl Effect {
    /// Every effect, in their order.
    pub const ALL: [Self; 13] = [
        Self::CloseRivalRanges,
        Self::CloseSoloQueueRanges,
        Self::MoreTrust,
        Self::BetterFirstTalks,
        Self::BetterTeamTalks,
        Self::PatientBoard,
        Self::GainFans,
        Self::LessTrust,
        Self::LessTrustFromVeterans,
        Self::FewerOffers,
        Self::HarsherNews,
        Self::ImpatientBoard,
        Self::LoseFans,
    ];

    /// Whether it helps the coach.
    #[must_use]
    pub const fn is_plus(self) -> bool {
        match self {
            Self::CloseRivalRanges
            | Self::CloseSoloQueueRanges
            | Self::MoreTrust
            | Self::BetterFirstTalks
            | Self::BetterTeamTalks
            | Self::PatientBoard
            | Self::GainFans => true,
            Self::LessTrust
            | Self::LessTrustFromVeterans
            | Self::FewerOffers
            | Self::HarsherNews
            | Self::ImpatientBoard
            | Self::LoseFans => false,
        }
    }

    /// Whether the game already has what it changes.
    #[must_use]
    pub const fn is_built(self) -> bool {
        matches!(
            self,
            Self::CloseRivalRanges
                | Self::MoreTrust
                | Self::BetterFirstTalks
                | Self::LessTrust
                | Self::LessTrustFromVeterans
        )
    }
}

/// Marks the id of a picture that comes with the game.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum PictureKind {}

impl Kind for PictureKind {
    const NAME: &'static str = "picture";
}

/// Names a picture, such as `picture:coach_1`.
pub type PictureId = Id<PictureKind>;

/// The person that the user plays.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Coach {
    /// What everyone calls them.
    pub name: Name,
    /// How people refer to them.
    pub pronouns: Pronouns,
    /// The country they are from.
    pub country: Country,
    /// What they did before.
    pub background: BackgroundId,
}

#[cfg(test)]
mod tests {
    use super::Effect;

    #[test]
    fn the_good_effects_come_first() {
        assert!(Effect::ALL.is_sorted());
        assert!(Effect::ALL.is_sorted_by_key(|effect| !effect.is_plus()));
        let good = Effect::ALL.iter().filter(|effect| effect.is_plus());
        assert_eq!(good.count(), 7);
    }

    #[test]
    fn only_the_narrow_ranges_are_built() {
        let built = Effect::ALL.into_iter().filter(|effect| effect.is_built());
        let expected = [
            Effect::CloseRivalRanges,
            Effect::MoreTrust,
            Effect::BetterFirstTalks,
            Effect::LessTrust,
            Effect::LessTrustFromVeterans,
        ];
        assert!(built.eq(expected));
    }
}
