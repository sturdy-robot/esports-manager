// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::str::FromStr;

use domain::{
    BadFact, Fact, Gap, Listed, Party, Place, PlayerFact, TauntFact, TeamFact, Theme, Voice,
};
use moba::GameFact;

/// Something that an article needs to be true about a match. The teams and the
/// players are the same in every genre, and the games aren't (ADR 0002).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum NewsFact {
    /// About the teams, the series or what was at stake.
    Team(TeamFact),
    /// About a player.
    Player(PlayerFact),
    /// About the games of a MOBA.
    Moba(GameFact),
    /// About a player who provokes a rival before a match.
    Taunt(TauntFact),
}

impl NewsFact {
    /// Finds a fact by its name in files, such as `WinnerWon` with 3.
    ///
    /// # Errors
    ///
    /// Returns what is wrong with the name or the number.
    pub fn named(name: &str, number: Option<i64>) -> Result<Self, BadFact> {
        let or_else = |found: Result<Self, BadFact>, next: Result<Self, BadFact>| match found {
            Err(BadFact::Unknown) => next,
            Ok(_) | Err(BadFact::NoNumber | BadFact::Count | BadFact::Amount) => found,
        };
        let team = TeamFact::named(name, number).map(Self::Team);
        let player = PlayerFact::named(name, number).map(Self::Player);
        let game = GameFact::named(name, number).map(Self::Moba);
        let taunt = TauntFact::named(name, number).map(Self::Taunt);
        or_else(or_else(or_else(team, player), game), taunt)
    }

    /// The name of every fact.
    pub fn names() -> impl Iterator<Item = &'static str> {
        let teams = TeamFact::ALL.iter().map(|(name, _)| *name);
        let players = PlayerFact::ALL.iter().map(|(name, _)| *name);
        let games = GameFact::ALL.iter().map(|(name, _)| *name);
        let taunts = TauntFact::ALL.iter().map(|(name, _)| *name);
        teams.chain(players).chain(games).chain(taunts)
    }

    /// Its name in files.
    #[must_use]
    pub fn name(&self) -> &'static str {
        match self {
            Self::Team(fact) => fact.name(),
            Self::Player(fact) => fact.name(),
            Self::Moba(fact) => fact.name(),
            Self::Taunt(fact) => fact.name(),
        }
    }

    /// Its number, if it has one.
    #[must_use]
    pub fn number(&self) -> Option<u32> {
        match self {
            Self::Team(fact) => fact.number(),
            Self::Player(fact) => fact.number(),
            Self::Moba(fact) => fact.number(),
            Self::Taunt(fact) => fact.number(),
        }
    }

    /// Whether it is about a player who provokes a rival, and not about a result.
    #[must_use]
    pub const fn is_trash_talk(&self) -> bool {
        matches!(self, Self::Taunt(_))
    }

    /// Everything that a text in this part of an article can name.
    #[must_use]
    pub fn gaps_in(place: Place, facts: &[Self]) -> Vec<Gap> {
        if !place.is_trash_talk() {
            return if place.introduces() {
                Self::gaps_before_quote(facts)
            } else {
                Self::gaps_of(facts)
            };
        }
        let mut gaps = Self::gaps_of_trash_talk(facts, place == Place::TargetSays);
        if place == Place::TauntTitle {
            gaps.push(Gap::SAID);
        }
        gaps
    }

    /// Everything that someone can name in a quote.
    #[must_use]
    pub fn gaps_said(voice: Voice, facts: &[Self]) -> Vec<Gap> {
        if voice.is_trash_talk() {
            return Self::gaps_of_trash_talk(facts, voice == Voice::Target);
        }
        // Nobody quotes someone inside of a quote.
        let own = Self::gaps_of(facts).into_iter();
        let own = own.filter(|gap| *gap != Gap::SAID);
        own.chain([Gap::SPEAKER]).collect()
    }

    /// Someone who answers always talks about the player who provoked them.
    fn gaps_of_trash_talk(facts: &[Self], is_answer: bool) -> Vec<Gap> {
        let own = facts.iter().flat_map(Fact::gaps).copied();
        let mut gaps: Vec<Gap> = Gap::OF_TRASH_TALK.into_iter().chain(own).collect();
        for gap in [Gap::TARGET, Gap::TARGET_ROLE] {
            if is_answer && !gaps.contains(&gap) {
                gaps.push(gap);
            }
        }
        gaps
    }

    /// Everything that a text about these facts can name.
    #[must_use]
    pub fn gaps_of(facts: &[Self]) -> Vec<Gap> {
        let has_player = facts.iter().any(|fact| fact.theme() == Theme::Player);
        let of_player = GameFact::OF_PLAYER.into_iter().filter(|_| has_player);
        let own = facts.iter().flat_map(Fact::gaps).copied();
        let mut gaps: Vec<Gap> = Gap::OF_MATCH.into_iter().chain(own).collect();
        gaps.extend(of_player);
        gaps.dedup();
        gaps
    }

    /// Everything that the words before a quote can name.
    #[must_use]
    pub fn gaps_before_quote(facts: &[Self]) -> Vec<Gap> {
        let mut gaps = Self::gaps_of(facts);
        gaps.extend([Gap::SPEAKER, Gap::SPEAKER_ROLE]);
        if !gaps.contains(&Gap::PLAYER) {
            gaps.push(Gap::PLAYER);
        }
        gaps
    }

    /// Everything that any text can name.
    #[must_use]
    pub fn every_gap() -> Vec<Gap> {
        let named = |name| Self::named(name, None).or_else(|_| Self::named(name, Some(1)));
        let all: Vec<Self> = Self::names().filter_map(|name| named(name).ok()).collect();
        let mut gaps = Self::gaps_before_quote(&all);
        gaps.extend(Self::gaps_in(Place::TauntTitle, &all));
        gaps.sort_unstable();
        gaps.dedup();
        gaps
    }
}

/// As a file has it, such as `WinnerWon(3)`.
impl FromStr for NewsFact {
    type Err = BadFact;

    /// Reads what [`Display`](std::fmt::Display) writes, such as `WinnerWon(3)`.
    fn from_str(text: &str) -> Result<Self, BadFact> {
        let Some((name, rest)) = text.split_once('(') else {
            return Self::named(text, None);
        };
        let number = rest
            .strip_suffix(')')
            .and_then(|number| number.parse().ok());
        number.map_or(Err(BadFact::Unknown), |number| {
            Self::named(name, Some(number))
        })
    }
}

impl std::fmt::Display for NewsFact {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.name())?;
        self.number()
            .map_or(Ok(()), |number| write!(formatter, "({number})"))
    }
}

impl Fact for NewsFact {
    fn is_like(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Team(one), Self::Team(other)) => one.is_like(other),
            (Self::Player(one), Self::Player(other)) => one.is_like(other),
            (Self::Moba(one), Self::Moba(other)) => one.is_like(other),
            (Self::Taunt(one), Self::Taunt(other)) => one.is_like(other),
            (Self::Team(_) | Self::Player(_) | Self::Moba(_) | Self::Taunt(_), _) => false,
        }
    }

    fn excludes(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Team(one), Self::Team(other)) => one.excludes(other),
            (Self::Player(one), Self::Player(other)) => one.excludes(other),
            (Self::Moba(one), Self::Moba(other)) => one.excludes(other),
            (Self::Taunt(one), Self::Taunt(other)) => one.excludes(other),
            // They are in articles of their own.
            (Self::Taunt(_), _) => true,
            (Self::Team(_) | Self::Player(_) | Self::Moba(_), _) => false,
        }
    }

    fn theme(&self) -> Theme {
        match self {
            Self::Team(fact) => fact.theme(),
            Self::Player(fact) => fact.theme(),
            Self::Moba(fact) => fact.theme(),
            Self::Taunt(fact) => fact.theme(),
        }
    }

    fn is_about_words(&self) -> bool {
        matches!(self, Self::Player(fact) if fact.is_about_words())
    }

    fn is_after_win(&self) -> bool {
        matches!(self, Self::Taunt(fact) if fact.is_after_win())
    }

    fn party(&self) -> Party {
        match self {
            Self::Team(fact) => fact.party(),
            Self::Player(fact) => fact.party(),
            Self::Moba(fact) => fact.party(),
            Self::Taunt(fact) => fact.party(),
        }
    }

    fn gaps(&self) -> &'static [Gap] {
        match self {
            Self::Team(fact) => fact.gaps(),
            Self::Player(fact) => fact.gaps(),
            Self::Moba(fact) => fact.gaps(),
            Self::Taunt(fact) => fact.gaps(),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use domain::{BadFact, Fact, Gap, Place, Voice};

    use super::NewsFact;

    fn fact(name: &str) -> NewsFact {
        let plain = NewsFact::named(name, None);
        plain.or_else(|_| NewsFact::named(name, Some(3))).unwrap()
    }

    #[test]
    fn three_facts_are_about_what_was_said() {
        let facts = NewsFact::names().filter(|name| fact(name).is_about_words());
        let facts: Vec<&str> = facts.collect();
        assert_eq!(facts, ["WinnerTalked", "LoserTalked", "AnsweredBack"]);
    }

    #[test]
    fn every_fact_has_a_name_of_its_own() {
        let names: Vec<&str> = NewsFact::names().collect();
        assert_eq!(names.iter().collect::<BTreeSet<_>>().len(), names.len());
        for name in names {
            let fact = fact(name);
            let number = fact.number().map(|number| format!("({number})"));
            let text = format!("{name}{}", number.unwrap_or_default());
            assert_eq!(fact.to_string(), text);
            assert!(fact.is_like(&fact));
            assert!(!fact.excludes(&fact), "{name}");
        }
        assert_eq!(NewsFact::named("Rain", None), Err(BadFact::Unknown));
        assert_eq!(NewsFact::named("Upset", Some(3)), Err(BadFact::NoNumber));
        assert_eq!(NewsFact::named("Comeback", None), Err(BadFact::Amount));
        assert_eq!(NewsFact::named("WinnerWon", None), Err(BadFact::Count));
    }

    /// The facts in the tables of the spec are those that the game knows.
    // spec: PKGE-038
    #[test]
    fn the_spec_names_every_fact() {
        let spec = include_str!("../../../docs/specs/storylines.md");
        let (_, tables) = spec.split_once("### Facts about the teams").unwrap();
        let (tables, _) = tables.split_once("All the player facts").unwrap();
        let cells = tables
            .lines()
            .filter_map(|line| line.strip_prefix("| `")?.split_once(" | "));
        let named: BTreeSet<&str> = cells
            .flat_map(|(names, _)| names.split("`, `"))
            .map(|name| name.trim_end_matches('`').split('(').next().unwrap())
            .collect();
        assert_eq!(named, NewsFact::names().collect());
    }

    #[test]
    fn facts_of_different_kinds_go_together() {
        let (team, player, game) = (fact("Upset"), fact("GreatDay"), fact("Long"));
        for (one, other) in [(team, player), (player, game), (game, team)] {
            assert!(!one.is_like(&other) && !one.excludes(&other));
        }
        assert!(fact("Sweep").excludes(&fact("LastGame")));
        assert!(fact("GreatDay").excludes(&fact("BadDay")));
        assert!(fact("Pentakill").excludes(&fact("QuadraKill")));
    }

    #[test]
    fn a_text_can_name_what_its_facts_have() {
        let names = |facts: &[&str]| {
            let facts: Vec<NewsFact> = facts.iter().map(|name| fact(name)).collect();
            let gaps = NewsFact::gaps_of(&facts).into_iter().map(Gap::as_str);
            gaps.collect::<BTreeSet<_>>()
        };
        let plain = names(&[]);
        assert!(plain.contains("winner") && !plain.contains("streak"));
        assert!(names(&["WinnerWon"]).contains("streak"));
        let player = names(&["GreatDay"]);
        assert!(player.contains("player") && player.contains("kda"));
        assert!(names(&["Comeback"]).contains("gold"));
        let words = names(&["LoserTalked"]);
        assert!(words.is_superset(&["target", "target_role", "said"].into()));
        let said = NewsFact::gaps_said(Voice::Player, &[fact("LoserTalked")]);
        assert!(said.contains(&Gap::TARGET) && !said.contains(&Gap::SAID));
        for facts in [&[][..], &[fact("GreatDay")]] {
            let gaps = NewsFact::gaps_before_quote(facts);
            let of_player = gaps.iter().filter(|gap| **gap == Gap::PLAYER);
            assert_eq!(of_player.count(), 1, "{facts:?}");
        }
        let every: BTreeSet<&str> = NewsFact::every_gap().into_iter().map(Gap::as_str).collect();
        for name in [
            "streak",
            "kda",
            "gold",
            "minutes",
            "player_team",
            "speaker_role",
        ] {
            assert!(every.contains(name), "{name}");
        }
    }

    #[test]
    fn a_fact_is_read_as_it_is_written() {
        for name in NewsFact::names() {
            let fact = NewsFact::named(name, None).or_else(|_| NewsFact::named(name, Some(7)));
            let fact = fact.unwrap();
            assert_eq!(fact.to_string().parse(), Ok(fact), "{name}");
        }
        for text in ["", "upset", "WinnerWon(3", "WinnerWon(x)", "WinnerWon()"] {
            assert_eq!(text.parse::<NewsFact>(), Err(BadFact::Unknown), "{text}");
        }
        assert_eq!("Upset(3)".parse::<NewsFact>(), Err(BadFact::NoNumber));
        assert_eq!("WinnerWon".parse::<NewsFact>(), Err(BadFact::Count));
    }

    #[test]
    fn facts_about_trash_talk_are_apart() {
        let apart = NewsFact::names().filter(|name| fact(name).is_trash_talk());
        let expected = [
            "AboutPlayer",
            "AboutTeam",
            "TalkerWonLast",
            "TalkerLostLast",
            "TalkerWon",
            "TalkerWonFinals",
            "BeforeFinal",
            "JustWon",
            "JustSwept",
            "JustWonTitle",
        ];
        assert_eq!(apart.collect::<Vec<_>>(), expected);
    }

    #[test]
    fn only_someone_who_talks_about_a_player_can_name_them() {
        let (player, team) = ([fact("AboutPlayer")], [fact("AboutTeam")]);
        let targets = |gaps: Vec<Gap>| {
            let of = |gap: &&Gap| [Gap::TARGET, Gap::TARGET_ROLE].contains(*gap);
            gaps.iter().filter(of).count()
        };
        assert_eq!(targets(NewsFact::gaps_in(Place::TalkerSays, &team)), 0);
        assert_eq!(targets(NewsFact::gaps_in(Place::TalkerSays, &player)), 2);
        assert_eq!(targets(NewsFact::gaps_said(Voice::Talker, &team)), 0);
        assert_eq!(targets(NewsFact::gaps_said(Voice::Talker, &player)), 2);
        // The rival always answers the one who provoked them.
        assert_eq!(targets(NewsFact::gaps_in(Place::TargetSays, &team)), 2);
        assert_eq!(targets(NewsFact::gaps_in(Place::TargetSays, &player)), 2);
        assert_eq!(targets(NewsFact::gaps_said(Voice::Target, &team)), 2);
        assert!(NewsFact::gaps_said(Voice::Target, &team).contains(&Gap::SPEAKER));
    }
}
