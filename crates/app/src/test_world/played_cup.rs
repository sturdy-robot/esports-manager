// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! A save in the middle of a small cup.

use std::collections::BTreeMap;

use domain::{BestOf, Match, Name, Region, Score, Tag, Team, Tournament};

use super::{content, key};
use crate::save::fake::OneTeam;
use crate::{KeptMatch, KeptTournament, TournamentPage, tournament_page};

pub(crate) const TEAMS: [&str; 3] = ["team:us", "team:strong", "team:weak"];

/// Who plays on which day, and how many games each won.
pub(crate) type Game<'a> = (&'a str, &'a str, &'a str, Option<(u8, u8)>);

pub(crate) fn save(tournament: Tournament, games: &[Game<'_>]) -> OneTeam {
    let rival = |id: &str| {
        let team = Team {
            name: Name::new(id).unwrap(),
            tag: Tag::new("TM").unwrap(),
            region: "region:brazil".parse().unwrap(),
            colour: None,
            genders: domain::WordGenders::default(),
        };
        (id.parse().unwrap(), team)
    };
    let best_of = BestOf::new(1).unwrap();
    let numbered = (1..).zip(games);
    let matches = numbered.map(|(number, (day, first, second, score))| KeptMatch {
        stage: key("all"),
        number,
        game: Match {
            date: day.parse().unwrap(),
            best_of,
            teams: (first.parse().unwrap(), second.parse().unwrap()),
        },
        score: score.and_then(|(first, second)| Score::new(best_of, first, second)),
    });
    let kept = KeptTournament {
        tournament,
        region: Some(Region {
            name: Name::new("Brazil").unwrap(),
        }),
        logo: None,
    };
    let mut save = OneTeam::us(None, content([])).on("2027-01-23");
    save.tournaments = BTreeMap::from([("tournament:cup".parse().unwrap(), kept)]);
    save.rivals = BTreeMap::from([rival("team:strong"), rival("team:weak")]);
    save.matches = BTreeMap::from([(key("one"), matches.collect())]);
    save
}

pub(crate) const GAMES: [Game<'_>; 3] = [
    ("2027-01-16", "team:weak", "team:us", Some((1, 0))),
    ("2027-01-16", "team:strong", "team:us", Some((1, 0))),
    ("2027-01-23", "team:weak", "team:strong", None),
];

pub(crate) fn page(tournament: Tournament, games: &[Game<'_>]) -> TournamentPage {
    let page = tournament_page(&mut save(tournament, games), "tournament:cup", None);
    page.unwrap().unwrap()
}
