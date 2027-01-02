// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What can be true about a player of a match that someone won.

use crate::Mark;

use super::listed::{Fact, Form, Listed, Party, Theme, is_same_kind};
use super::template::Gap;

/// Something that a storyline needs to be true about a player. All those of one
/// storyline are about the same one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum PlayerFact {
    /// Nobody in the winning team was better.
    Best,
    /// Nobody in the losing team was worse.
    Worst,
    /// The match was excellent for the player, or perfect.
    GreatDay,
    /// The match was terrible for the player.
    BadDay,
    /// The player had a great day, and the team lost.
    WonAlone,
    /// The player has been one of the best of the league.
    IsStar,
    /// It is the player's first season.
    IsRookie,
    /// It is the player's first match.
    IsDebut,
    /// The player had retired, and came back.
    IsBack,
    /// The player beat a team they used to play for.
    OldTeam,
    /// The player replaced someone, and the team won from then on.
    CameIn,
}

/// How a match went for one player.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlayerDay {
    /// How well they did.
    pub mark: Mark,
    /// Whether their team won.
    pub has_won: bool,
    /// Whether they were the best of the winners, or the worst of the losers.
    pub is_extreme: bool,
    /// Whether they were a star of the league before this match.
    pub is_star: bool,
}

impl PlayerDay {
    /// Whether this is true about the player.
    #[must_use]
    pub fn has(&self, fact: PlayerFact) -> bool {
        let is_great = self.mark >= Mark::Excellent;
        match fact {
            PlayerFact::Best => self.has_won && self.is_extreme,
            PlayerFact::Worst => !self.has_won && self.is_extreme,
            PlayerFact::GreatDay => is_great,
            PlayerFact::BadDay => self.mark == Mark::Terrible,
            PlayerFact::WonAlone => is_great && !self.has_won,
            PlayerFact::IsStar => self.is_star,
            // The game has no transfers, past seasons or substitutes yet.
            PlayerFact::IsRookie
            | PlayerFact::IsDebut
            | PlayerFact::IsBack
            | PlayerFact::OldTeam
            | PlayerFact::CameIn => false,
        }
    }
}

impl Fact for PlayerFact {
    fn is_like(&self, other: &Self) -> bool {
        is_same_kind(self, other)
    }

    fn excludes(&self, other: &Self) -> bool {
        matches!(
            (self, other),
            (Self::GreatDay | Self::WonAlone, Self::BadDay)
                | (
                    Self::Best | Self::CameIn | Self::OldTeam,
                    Self::Worst | Self::WonAlone
                )
                | (Self::IsBack, Self::IsRookie | Self::IsDebut)
                | (Self::IsStar, Self::IsDebut)
        )
    }

    fn theme(&self) -> Theme {
        Theme::Player
    }

    fn party(&self) -> Party {
        if matches!(self, Self::Worst | Self::WonAlone) {
            Party::Loser
        } else {
            Party::Winner
        }
    }

    fn gaps(&self) -> &'static [Gap] {
        &[Gap::PLAYER, Gap::PLAYER_TEAM]
    }
}

impl Listed for PlayerFact {
    const ALL: &'static [(&'static str, Form<Self>)] = &[
        ("Best", Form::Plain(Self::Best)),
        ("Worst", Form::Plain(Self::Worst)),
        ("GreatDay", Form::Plain(Self::GreatDay)),
        ("BadDay", Form::Plain(Self::BadDay)),
        ("WonAlone", Form::Plain(Self::WonAlone)),
        ("IsStar", Form::Plain(Self::IsStar)),
        ("IsRookie", Form::Plain(Self::IsRookie)),
        ("IsDebut", Form::Plain(Self::IsDebut)),
        ("IsBack", Form::Plain(Self::IsBack)),
        ("OldTeam", Form::Plain(Self::OldTeam)),
        ("CameIn", Form::Plain(Self::CameIn)),
    ];

    fn number(&self) -> Option<u32> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::{PlayerDay, PlayerFact};
    use crate::Mark;
    use crate::news::listed::{Fact, Listed, Party, Theme};

    fn facts(mark: Mark, has_won: bool, is_extreme: bool, is_star: bool) -> Vec<&'static str> {
        let day = PlayerDay {
            mark,
            has_won,
            is_extreme,
            is_star,
        };
        let all = PlayerFact::ALL.iter().map(|(name, _)| *name);
        all.filter(|name| day.has(PlayerFact::named(name, None).unwrap()))
            .collect()
    }

    #[test]
    fn a_mark_says_how_the_day_was() {
        assert_eq!(
            facts(Mark::Perfect, true, true, false),
            ["Best", "GreatDay"]
        );
        assert_eq!(
            facts(Mark::Excellent, false, false, false),
            ["GreatDay", "WonAlone"]
        );
        let ordinary = [(Mark::Awesome, true), (Mark::Bad, false)];
        let found = ordinary.map(|(mark, has_won)| facts(mark, has_won, false, false).len());
        assert_eq!(found, [0, 0]);
        let star = facts(Mark::Terrible, false, true, true);
        assert_eq!(star, ["Worst", "BadDay", "IsStar"]);
    }

    #[test]
    fn each_one_is_about_a_player() {
        for (name, _) in PlayerFact::ALL {
            let fact = PlayerFact::named(name, None).unwrap();
            assert_eq!((fact.name(), fact.number()), (*name, None));
            assert_eq!((fact.theme(), fact.gaps().len()), (Theme::Player, 2));
            let is_loser = matches!(fact, PlayerFact::Worst | PlayerFact::WonAlone);
            assert_eq!(fact.party() == Party::Loser, is_loser, "{name}");
        }
    }

    #[test]
    fn some_are_never_true_together() {
        assert!(PlayerFact::GreatDay.excludes(&PlayerFact::BadDay));
        assert!(PlayerFact::Best.excludes(&PlayerFact::Worst));
        assert!(PlayerFact::Best.excludes(&PlayerFact::WonAlone));
        assert!(PlayerFact::IsBack.excludes(&PlayerFact::IsRookie));
        assert!(PlayerFact::IsStar.excludes(&PlayerFact::IsDebut));
        assert!(!PlayerFact::IsStar.excludes(&PlayerFact::BadDay));
    }
}
