// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::{BTreeMap, BTreeSet};

use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;

use super::{Available, Draft, Scoop, compose};
use crate::news::excerpt::{ExcerptId, Place, RegionSide, Rule, Subject};
use crate::news::listed::{Fact, Form, Listed, Party, Theme};
use crate::{Gap, PlayerFact, PlayerId, PortalId, StorylineId, TeamFact, Tone};

/// Facts about the teams and about players, as a game has.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Any {
    Team(TeamFact),
    Player(PlayerFact),
}

impl Any {
    fn named(name: &str) -> Self {
        let player = PlayerFact::named(name, None).map(Self::Player);
        let number = TeamFact::ALL.iter().find(|(own, _)| *own == name);
        let number = number.and_then(|(_, form)| matches!(form, Form::Count(_)).then_some(3));
        player
            .or_else(|_| TeamFact::named(name, number).map(Self::Team))
            .unwrap()
    }
}

impl Fact for Any {
    fn is_like(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Team(one), Self::Team(other)) => one.is_like(other),
            (Self::Player(one), Self::Player(other)) => one.is_like(other),
            _ => false,
        }
    }

    fn excludes(&self, _: &Self) -> bool {
        false
    }

    fn theme(&self) -> Theme {
        match self {
            Self::Team(fact) => fact.theme(),
            Self::Player(fact) => fact.theme(),
        }
    }

    fn party(&self) -> Party {
        Party::Winner
    }

    fn gaps(&self) -> &'static [Gap] {
        &[]
    }
}

struct Match {
    facts: Vec<Any>,
    /// What is true about each player.
    players: BTreeMap<PlayerId, Vec<Any>>,
    order: Vec<PlayerId>,
    unknown: Option<Gap>,
    side: Option<RegionSide>,
}

impl Scoop<Any> for Match {
    fn players(&self) -> &[PlayerId] {
        &self.order
    }

    fn holds(&self, fact: &Any, player: Option<&PlayerId>) -> bool {
        let own = player.and_then(|player| self.players.get(player));
        self.facts.contains(fact) || own.is_some_and(|facts| facts.contains(fact))
    }

    fn knows(&self, gap: Gap, _: &[Any], _: Option<&PlayerId>) -> bool {
        self.unknown != Some(gap)
    }

    fn side(&self, _: &PortalId) -> Option<RegionSide> {
        self.side
    }
}

fn facts(names: &str) -> Vec<Any> {
    names.split_whitespace().map(Any::named).collect()
}

/// A match in which these are true. Each player has a name and facts.
fn about(names: &str, players: &[(&str, &str)]) -> Match {
    let id = |name: &str| -> PlayerId { format!("player:{name}").parse().unwrap() };
    Match {
        facts: facts(names),
        players: players
            .iter()
            .map(|(name, own)| (id(name), facts(own)))
            .collect(),
        order: players.iter().map(|(name, _)| id(name)).collect(),
        unknown: None,
        side: None,
    }
}

fn id(name: &str) -> ExcerptId {
    format!("excerpt:{name}").parse().unwrap()
}

fn storyline(name: &str) -> StorylineId {
    format!("storyline:{name}").parse().unwrap()
}

type All = BTreeMap<ExcerptId, Available<Any>>;

/// An excerpt of this portal. `subject` is a storyline after `=`, or facts.
fn add(all: &mut All, portal: &str, name: &str, place: Place, subject: &str) {
    let subject = match subject.strip_prefix('=') {
        Some(of) => Subject::Storyline(storyline(of)),
        None if subject.is_empty() => Subject::Any,
        None => Subject::Facts(facts(subject)),
    };
    let rule = Rule {
        portal: format!("portal:{portal}").parse().unwrap(),
        place,
        subject,
        unless: Vec::new(),
        side: None,
        is_harsh: false,
    };
    let available = Available {
        rule,
        gaps: BTreeSet::new(),
        last_used: None,
    };
    assert_eq!(all.insert(id(name), available), None);
}

/// A portal that can write about any match.
fn portal(name: &str) -> All {
    let mut all = All::new();
    for (short, place) in [
        ("t", Place::Title),
        ("s", Place::Summary),
        ("r", Place::Result),
    ] {
        add(&mut all, name, &format!("{short}_{name}"), place, "");
    }
    all
}

fn draft(all: &All, storylines: &[(&str, &str)], about: &Match, tone: Tone) -> Option<Draft<Any>> {
    let storylines: Vec<_> = storylines
        .iter()
        .map(|(name, own)| (storyline(name), facts(own)))
        .collect();
    compose(
        all,
        &storylines,
        about,
        tone,
        &mut ChaCha8Rng::seed_from_u64(1),
    )
}

/// The names of the excerpts, in order, with the player of each one.
fn names(draft: &Draft<Any>) -> String {
    let name = |(id, player): &(ExcerptId, Option<PlayerId>)| {
        let player = player.as_ref().map(ToString::to_string);
        let player = player.map_or_else(String::new, |one| one.replace("player:", "@"));
        format!("{}{player}", id.to_string().replace("excerpt:", ""))
    };
    draft
        .excerpts
        .iter()
        .map(name)
        .collect::<Vec<_>>()
        .join(" ")
}

fn told(all: &All, storylines: &[(&str, &str)], about: &Match) -> String {
    names(&draft(all, storylines, about, Tone::Any).unwrap())
}

// spec: NEWS-022
#[test]
fn an_ordinary_match_has_its_result() {
    let all = portal("a");
    assert_eq!(told(&all, &[], &about("", &[])), "t_a s_a r_a");
    // Without a title there is no article.
    let mut less = all;
    less.remove(&id("t_a"));
    assert_eq!(draft(&less, &[], &about("", &[]), Tone::Any), None);
}

// spec: NEWS-018
#[test]
fn the_storyline_leads_the_title_and_a_paragraph() {
    let mut all = portal("a");
    add(&mut all, "a", "t_upset", Place::Title, "=upset");
    add(&mut all, "a", "t_wins", Place::Title, "WinnerWon");
    add(&mut all, "a", "d_upset", Place::Detail, "=upset");
    add(&mut all, "a", "d_wins", Place::Detail, "WinnerWon");
    let lines = [("upset", "Upset")];
    let one = about("Upset WinnerWon", &[]);
    assert_eq!(told(&all, &lines, &one), "t_upset s_a r_a d_upset d_wins");
    let with_lead = draft(&all, &lines, &one, Tone::Any).unwrap();
    assert_eq!((with_lead.lead, with_lead.about), (Some(0), facts("Upset")));
    let without = draft(&all, &[], &one, Tone::Any).unwrap();
    assert_eq!(without.lead, None);
    let is_about_wins = names(&without).starts_with("t_wins");
    assert_eq!(without.about.len(), usize::from(is_about_wins));
    // The result can tell it, and then no other paragraph does.
    add(&mut all, "a", "r_upset", Place::Result, "=upset");
    assert_eq!(told(&all, &lines, &one), "t_upset s_a r_upset d_wins");
}

#[test]
fn a_title_about_a_part_of_the_storyline_is_the_next_best() {
    let mut all = portal("a");
    add(&mut all, "a", "d_lead", Place::Detail, "=lead");
    add(&mut all, "a", "t_part", Place::Title, "Upset");
    add(&mut all, "a", "t_other", Place::Title, "Sweep");
    add(&mut all, "a", "t_both", Place::Title, "Upset Sweep");
    let lines = [("lead", "Upset Final")];
    let one = about("Upset Final Sweep", &[]);
    assert_eq!(told(&all, &lines, &one), "t_part s_a r_a d_lead");
}

#[test]
fn a_portal_leads_with_the_first_storyline_it_has_words_for() {
    let mut all = portal("a");
    add(&mut all, "a", "t_second", Place::Title, "=second");
    add(&mut all, "a", "t_third", Place::Title, "=third");
    // A summary alone isn't enough to lead.
    add(&mut all, "a", "s_first", Place::Summary, "=first");
    let lines = [("first", "Final"), ("second", "Upset"), ("third", "Sweep")];
    let one = about("Upset Sweep Final", &[]);
    let draft = draft(&all, &lines, &one, Tone::Any).unwrap();
    assert_eq!((draft.lead, &*names(&draft)), (Some(1), "t_second s_a r_a"));
}

// spec: NEWS-019
#[test]
fn a_thing_is_told_once() {
    let mut all = portal("a");
    add(&mut all, "a", "t_wins", Place::Title, "WinnerWon");
    add(&mut all, "a", "s_wins", Place::Summary, "WinnerWon");
    add(&mut all, "a", "d_wins", Place::Detail, "WinnerWon");
    add(
        &mut all,
        "a",
        "d_wins_first",
        Place::Detail,
        "WinnerWon WinnerFirst",
    );
    add(&mut all, "a", "d_first", Place::Detail, "WinnerFirst");
    let mut seen = BTreeSet::new();
    for last in 0..4 {
        // Each one in turn was used a moment ago.
        for (place, one) in (0..).zip(all.values_mut()) {
            one.last_used = (place % 4 == last).then_some(9);
        }
        let told = told(&all, &[], &about("WinnerWon WinnerFirst", &[]));
        assert!(told.matches("d_wins").count() <= 1, "{told}");
        assert!(told.matches("_first").count() <= 1, "{told}");
        assert!(!told.starts_with("t_wins s_wins"), "{told}");
        seen.insert(told);
    }
    assert!(seen.len() > 1);
}

#[test]
fn paragraphs_come_in_order() {
    let mut all = portal("a");
    add(&mut all, "a", "d1_table", Place::Detail, "WinnerFirst");
    add(&mut all, "a", "d2_match", Place::Detail, "Sweep");
    add(
        &mut all,
        "a",
        "d3_both",
        Place::Detail,
        "LastGame LoserLast",
    );
    add(&mut all, "a", "d4_player", Place::Detail, "Best");
    add(&mut all, "a", "d5_line", Place::Detail, "=second");
    add(&mut all, "a", "d6_lead", Place::Detail, "=lead");
    let lines = [("lead", "Upset"), ("second", "Final")];
    let all_true = "Upset Final Sweep LastGame WinnerFirst LoserLast";
    let one = about(all_true, &[("x", "Best")]);
    // There is room for three.
    assert_eq!(
        told(&all, &lines, &one),
        "t_a s_a r_a d6_lead d5_line d4_player@x"
    );
    let plain = told(&all, &[], &one);
    assert!(
        plain.starts_with("t_a s_a r_a d4_player@x d2_match d"),
        "{plain}"
    );
}

// spec: STRY-005
#[test]
fn the_facts_of_one_excerpt_are_about_one_player() {
    let mut all = portal("a");
    add(&mut all, "a", "d_star", Place::Detail, "IsStar BadDay");
    let split = about("", &[("star", "IsStar"), ("rookie", "BadDay")]);
    assert_eq!(told(&all, &[], &split), "t_a s_a r_a");
    let fell = about("", &[("rookie", "BadDay"), ("star", "IsStar BadDay")]);
    assert_eq!(told(&all, &[], &fell), "t_a s_a r_a d_star@star");
}

#[test]
fn each_player_has_one_paragraph() {
    let mut all = portal("a");
    add(&mut all, "a", "d_best", Place::Detail, "Best");
    add(&mut all, "a", "d_great", Place::Detail, "GreatDay");
    let alone = about("", &[("x", "Best GreatDay")]);
    let found = told(&all, &[], &alone);
    assert!(
        ["d_best@x", "d_great@x"]
            .iter()
            .any(|one| found.ends_with(one)),
        "{found}"
    );
    assert_eq!(found.matches('@').count(), 1);
    let two = about("", &[("x", "Best GreatDay"), ("y", "GreatDay")]);
    assert_eq!(told(&all, &[], &two).matches('@').count(), 2);
}

// spec: NEWS-021
#[test]
fn an_excerpt_stays_out_of_a_match_it_does_not_suit() {
    let mut all = portal("a");
    add(&mut all, "a", "d_best", Place::Detail, "Best");
    all.get_mut(&id("d_best")).unwrap().rule.unless = facts("IsStar Sweep");
    let best = [("x", "Best")];
    assert!(told(&all, &[], &about("", &best)).ends_with("d_best@x"));
    assert!(told(&all, &[], &about("Sweep", &best)).ends_with("r_a"));
    assert!(told(&all, &[], &about("", &[("x", "Best IsStar")])).ends_with("r_a"));
}

// spec: NEWS-020
#[test]
fn nothing_is_named_that_is_not_there() {
    let mut all = portal("a");
    let next = Gap::name("winner_next");
    add(&mut all, "a", "d_next", Place::Detail, "Sweep");
    all.get_mut(&id("d_next")).unwrap().gaps = [Gap::WINNER, next].into();
    let mut one = about("Sweep", &[]);
    assert!(told(&all, &[], &one).ends_with("d_next"));
    one.unknown = Some(next);
    assert!(told(&all, &[], &one).ends_with("r_a"));
}

// spec: NEWS-014
#[test]
fn a_harsh_excerpt_depends_on_the_tone() {
    let mut all = portal("a");
    add(&mut all, "a", "t_harsh", Place::Title, "");
    all.get_mut(&id("t_harsh")).unwrap().rule.is_harsh = true;
    all.get_mut(&id("t_harsh")).unwrap().last_used = Some(3);
    let with = |tone| names(&draft(&all, &[], &about("", &[]), tone).unwrap());
    assert_eq!(with(Tone::Kind), "t_a s_a r_a");
    assert_eq!(with(Tone::Any), "t_a s_a r_a");
    assert_eq!(with(Tone::Harsh), "t_harsh s_a r_a");
}

#[test]
fn a_side_needs_a_match_against_another_region() {
    let mut all = portal("a");
    add(&mut all, "a", "d_won", Place::Detail, "Sweep");
    all.get_mut(&id("d_won")).unwrap().rule.side = Some(RegionSide::Won);
    let with = |side| {
        let one = Match {
            side,
            ..about("Sweep", &[])
        };
        told(&all, &[], &one).ends_with("d_won")
    };
    assert_eq!(
        [None, Some(RegionSide::Lost), Some(RegionSide::Won)].map(with),
        [false, false, true]
    );
}

// spec: NEWS-013
#[test]
fn portals_and_excerpts_take_turns() {
    let mut all = portal("a");
    all.extend(portal("b"));
    add(&mut all, "a", "t_a2", Place::Title, "");
    let mut titles = Vec::new();
    for number in 1..=6 {
        let draft = draft(&all, &[], &about("", &[]), Tone::Any).unwrap();
        for (id, _) in &draft.excerpts {
            all.get_mut(id).unwrap().last_used = Some(number);
        }
        titles.push(draft.excerpts[0].0.to_string());
    }
    let count = |title: &str| titles.iter().filter(|one| one.ends_with(title)).count();
    assert_eq!(count("t_b"), 3);
    assert!(count("t_a2") >= 1 && count("t_a") >= 1, "{titles:?}");
    assert!(
        titles.windows(2).all(|pair| pair[0] != pair[1]),
        "{titles:?}"
    );
}
