// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What the news knows when a player provokes a rival.

use crate::{Count, History, Moment};

use super::Gap;
use super::listed::{Fact, Form, Listed, Party, Theme, is_same_kind};

/// Something that can be true when a player, the talker, provokes a rival.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum TauntFact {
    /// It is about one player of the other team.
    AboutPlayer,
    /// It is about the whole other team.
    AboutTeam,
    /// The talker's team won the last match between the two.
    TalkerWonLast,
    /// The talker's team lost the last match between the two.
    TalkerLostLast,
    /// The talker's team won at least this many matches in a row between the two.
    TalkerWon(Count),
    /// The talker's team won at least this many of their last finals in a row.
    TalkerWonFinals(Count),
    /// The next match decides the title.
    BeforeFinal,
    /// The talker's team has just won against the other one.
    JustWon,
    /// It has just won without losing a game.
    JustSwept,
    /// It has just won the title.
    JustWonTitle,
}

/// What is going on when a player provokes a rival.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Taunt {
    /// Whether it is about the whole other team.
    pub is_about_team: bool,
    /// When the player does it.
    pub moment: Moment,
    /// How the talker's team did against the other one. After a win, that match is
    /// the newest one.
    pub history: History,
    /// Whether the match before or after it decides the title.
    pub is_final: bool,
    /// Whether the talker's team has just won without losing a game.
    pub is_sweep: bool,
}

impl Taunt {
    /// Whether this is true.
    #[must_use]
    pub fn has(&self, fact: TauntFact) -> bool {
        let Self {
            is_about_team,
            moment,
            history,
            is_final,
            is_sweep,
        } = self;
        let has_won = *moment == Moment::AfterWin;
        match fact {
            TauntFact::AboutPlayer => !is_about_team,
            TauntFact::AboutTeam => *is_about_team,
            // After a win, that is no news.
            TauntFact::TalkerWonLast => {
                !has_won && history.has_won_last == Some(true) && !history.has_run()
            }
            TauntFact::TalkerLostLast => history.has_won_last == Some(false),
            TauntFact::TalkerWon(least) => history.won >= least.get(),
            TauntFact::TalkerWonFinals(least) => history.finals >= least.get(),
            TauntFact::BeforeFinal => !has_won && *is_final,
            TauntFact::JustWon => has_won,
            TauntFact::JustSwept => has_won && *is_sweep,
            TauntFact::JustWonTitle => has_won && *is_final,
        }
    }

    /// The number that a text about this fact calls a streak.
    #[must_use]
    pub const fn streak(&self, fact: TauntFact) -> Option<usize> {
        if let TauntFact::TalkerWon(_) = fact {
            Some(self.history.won)
        } else if let TauntFact::TalkerWonFinals(_) = fact {
            Some(self.history.finals)
        } else {
            None
        }
    }
}

impl TauntFact {
    /// Which one an article would rather talk about. A lower one comes first.
    #[must_use]
    pub const fn rank(self) -> u8 {
        match self {
            Self::TalkerWonFinals(_) => 0,
            Self::TalkerWon(_) => 1,
            Self::BeforeFinal | Self::JustWonTitle => 2,
            Self::AboutPlayer
            | Self::AboutTeam
            | Self::TalkerWonLast
            | Self::TalkerLostLast
            | Self::JustWon
            | Self::JustSwept => 3,
        }
    }
}

impl Fact for TauntFact {
    fn is_like(&self, other: &Self) -> bool {
        is_same_kind(self, other)
    }

    fn excludes(&self, other: &Self) -> bool {
        matches!(
            (self, other),
            (Self::AboutPlayer, Self::AboutTeam)
                | (
                    Self::TalkerLostLast,
                    Self::TalkerWonLast | Self::TalkerWon(_)
                )
        ) || (self.is_after_win()
            && matches!(
                other,
                Self::TalkerLostLast | Self::TalkerWonLast | Self::BeforeFinal
            ))
    }

    fn theme(&self) -> Theme {
        Theme::Match
    }

    /// Only an article about a result asks.
    fn party(&self) -> Party {
        Party::Winner
    }

    fn gaps(&self) -> &'static [Gap] {
        match self {
            Self::AboutPlayer => &[Gap::TARGET, Gap::TARGET_ROLE],
            Self::TalkerWonLast | Self::TalkerLostLast => &[Gap::LAST_SCORE],
            Self::TalkerWon(_) | Self::TalkerWonFinals(_) => &[Gap::STREAK],
            Self::JustWon | Self::JustSwept | Self::JustWonTitle => &[Gap::SCORE],
            Self::AboutTeam | Self::BeforeFinal => &[],
        }
    }

    fn is_after_win(&self) -> bool {
        matches!(self, Self::JustWon | Self::JustSwept | Self::JustWonTitle)
    }
}

impl Listed for TauntFact {
    const ALL: &'static [(&'static str, Form<Self>)] = &[
        ("AboutPlayer", Form::Plain(Self::AboutPlayer)),
        ("AboutTeam", Form::Plain(Self::AboutTeam)),
        ("TalkerWonLast", Form::Plain(Self::TalkerWonLast)),
        ("TalkerLostLast", Form::Plain(Self::TalkerLostLast)),
        ("TalkerWon", Form::Count(Self::TalkerWon)),
        ("TalkerWonFinals", Form::Count(Self::TalkerWonFinals)),
        ("BeforeFinal", Form::Plain(Self::BeforeFinal)),
        ("JustWon", Form::Plain(Self::JustWon)),
        ("JustSwept", Form::Plain(Self::JustSwept)),
        ("JustWonTitle", Form::Plain(Self::JustWonTitle)),
    ];

    fn number(&self) -> Option<u32> {
        if let Self::TalkerWon(count) | Self::TalkerWonFinals(count) = self {
            u32::try_from(count.get()).ok()
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Taunt, TauntFact};
    use crate::{Count, Fact, History, Listed, Meeting, Moment};

    fn taunt(matches: &[(bool, bool)]) -> Taunt {
        let meetings = matches.iter().map(|(has_won, is_final)| Meeting {
            has_won: *has_won,
            is_final: *is_final,
        });
        Taunt {
            history: History::new(&meetings.collect::<Vec<_>>()),
            ..Taunt::default()
        }
    }

    fn named(name: &str, number: Option<i64>) -> TauntFact {
        TauntFact::named(name, number).unwrap()
    }

    /// Every fact that is true, with the number 2 for those that need one.
    fn all(taunt: &Taunt) -> Vec<&'static str> {
        let names = TauntFact::ALL.iter().map(|(name, _)| *name);
        names
            .filter(|name| {
                let fact = TauntFact::named(name, None);
                taunt.has(fact.unwrap_or_else(|_| named(name, Some(2))))
            })
            .collect()
    }

    #[test]
    fn a_taunt_knows_what_it_is_about() {
        let none = Taunt::default();
        assert_eq!(all(&none), ["AboutPlayer"]);
        let team = Taunt {
            is_about_team: true,
            is_final: true,
            ..none
        };
        assert_eq!(all(&team), ["AboutTeam", "BeforeFinal"]);
    }

    // spec: PRES-010
    #[test]
    fn a_taunt_knows_how_the_teams_did() {
        let lost = taunt(&[(false, false), (true, true), (true, true)]);
        assert_eq!(
            all(&lost),
            ["AboutPlayer", "TalkerLostLast", "TalkerWonFinals"]
        );
        let won = taunt(&[(true, false), (true, true), (false, false)]);
        assert_eq!(all(&won), ["AboutPlayer", "TalkerWonLast", "TalkerWon"]);
        // A longer run says more than the last match does.
        let run = taunt(&[(true, false); 3]);
        assert_eq!(all(&run), ["AboutPlayer", "TalkerWon"]);
        let finals = taunt(&[(true, true), (false, false), (true, true)]);
        assert_eq!(all(&finals), ["AboutPlayer", "TalkerWonFinals"]);
        let streak = |taunt: &Taunt, name| taunt.streak(named(name, Some(2)));
        let many = taunt(&[(true, true), (true, false), (true, true), (true, true)]);
        assert_eq!(streak(&many, "TalkerWon"), Some(4));
        assert_eq!(streak(&many, "TalkerWonFinals"), Some(3));
        assert_eq!(many.streak(TauntFact::TalkerWonLast), None);
        assert!(!many.has(named("TalkerWon", Some(5))));
    }

    // spec: PRES-022
    #[test]
    fn a_taunt_after_a_win_knows_how_it_was() {
        let after = |matches: &[(bool, bool)]| Taunt {
            moment: Moment::AfterWin,
            ..taunt(matches)
        };
        // The last match is the one that they have just won.
        let once = after(&[(true, false), (false, false)]);
        assert_eq!(all(&once), ["AboutPlayer", "JustWon"]);
        let title = Taunt {
            is_final: true,
            is_sweep: true,
            ..after(&[(true, true), (true, true)])
        };
        let expected = [
            "AboutPlayer",
            "TalkerWon",
            "TalkerWonFinals",
            "JustWon",
            "JustSwept",
            "JustWonTitle",
        ];
        assert_eq!(all(&title), expected);
        // Nobody sweeps a match that is still to come.
        let before = Taunt {
            moment: Moment::BeforeMatch,
            ..title
        };
        let expected = ["AboutPlayer", "TalkerWon", "TalkerWonFinals", "BeforeFinal"];
        assert_eq!(all(&before), expected);
    }

    #[test]
    fn a_win_of_today_never_goes_with_an_older_one() {
        let after = ["JustWon", "JustSwept", "JustWonTitle"].map(|name| named(name, None));
        for fact in after {
            assert!(fact.is_after_win());
            for other in ["TalkerWonLast", "TalkerLostLast", "BeforeFinal"] {
                assert!(fact.excludes(&named(other, None)), "{fact:?} {other}");
            }
            assert!(!fact.excludes(&TauntFact::AboutPlayer));
            assert!(!fact.excludes(&TauntFact::TalkerWon(Count::ONE)));
            assert!(after.iter().all(|other| !fact.excludes(other)));
        }
        assert!(!TauntFact::BeforeFinal.is_after_win());
        assert!(!TauntFact::BeforeFinal.excludes(&TauntFact::TalkerWonLast));
    }

    #[test]
    fn facts_that_say_the_opposite_never_go_together() {
        let run = TauntFact::TalkerWon(Count::ONE);
        assert!(TauntFact::AboutPlayer.excludes(&TauntFact::AboutTeam));
        assert!(TauntFact::TalkerLostLast.excludes(&TauntFact::TalkerWonLast));
        assert!(TauntFact::TalkerLostLast.excludes(&run));
        // The last final can be longer ago than the last match.
        let finals = TauntFact::TalkerWonFinals(Count::ONE);
        assert!(!TauntFact::TalkerLostLast.excludes(&finals));
        assert!(run.is_like(&named("TalkerWon", Some(3))) && !run.is_like(&finals));
        assert_eq!(
            (run.number(), TauntFact::AboutTeam.number()),
            (Some(1), None)
        );
    }
}
