// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::BTreeMap;

use domain::{Team, TeamId};
use serde::Serialize;
use specta::Type;

use crate::own_match::own_page;
use crate::results::plays_on;
use crate::{BrokenSave, Now, Save, Svg, TournamentSummary};

/// What every page of a career shows around it.
#[derive(Debug, PartialEq, Eq, Serialize, Type)]
pub struct Career {
    /// The user's team.
    pub team: TeamSummary,
    /// The day it is in the game, such as `2027-02-10`.
    pub today: String,
    /// Whether the team still has to play today. Until then, time doesn't move.
    pub has_match_today: bool,
    /// The league that the team plays in, if it has one.
    pub league: Option<OwnLeague>,
}

/// The league of the user's team.
#[derive(Debug, PartialEq, Eq, Serialize, Type)]
pub struct OwnLeague {
    /// The league.
    pub tournament: TournamentSummary,
    /// The place of the team in the stage in progress. Before the first match,
    /// and in a stage without a table, it has none.
    pub place: Option<u32>,
    /// The play-in or the playoffs in which the team still plays.
    pub bracket: Option<String>,
}

/// What every mention of a team needs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct TeamSummary {
    /// Its id, such as `team:jacare`.
    pub id: String,
    /// Its full name.
    pub name: String,
    /// Its logo, as the text of an SVG picture. Not every team has one.
    pub logo: Option<String>,
}

impl TeamSummary {
    pub(crate) fn new(id: &TeamId, team: &Team, logo: Option<&Svg>) -> Self {
        Self {
            id: id.to_string(),
            name: team.name.to_string(),
            logo: logo.map(|Svg(text)| text.clone()),
        }
    }
}

/// The teams that a page names. It reads each one once.
#[derive(Debug, Default)]
pub(crate) struct KnownTeams(BTreeMap<TeamId, TeamSummary>);

impl KnownTeams {
    pub(crate) fn summary(
        &mut self,
        save: &mut impl Save,
        id: &TeamId,
    ) -> Result<TeamSummary, BrokenSave> {
        if let Some(known) = self.0.get(id) {
            return Ok(known.clone());
        }
        let (team, logo) = save.team(id)?;
        let summary = TeamSummary::new(id, &team, logo.as_ref());
        self.0.insert(id.clone(), summary.clone());
        Ok(summary)
    }
}

/// Shows the user's career.
///
/// # Errors
///
/// Returns an error if the save is damaged.
pub fn career(save: &mut impl Save) -> Result<Career, BrokenSave> {
    let Now { today, team: id } = save.now()?;
    let (team, logo) = save.team(&id)?;
    let has_match_today = plays_on(save, &id, today)?;
    let league = own_page(save, None)?.map(|page| OwnLeague {
        place: page.own_place(),
        bracket: page.own_bracket().map(ToOwned::to_owned),
        tournament: page.tournament,
    });
    Ok(Career {
        has_match_today,
        league,
        team: TeamSummary::new(&id, &team, logo.as_ref()),
        today: today.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use domain::{BestOf, Match};

    use super::{Career, TeamSummary, career};
    use crate::save::fake::{Broken, OneTeam, broken};
    use crate::test_world::played_cup::{GAMES, Game, TEAMS, save};
    use crate::test_world::{cup, key};
    use crate::{DueMatch, MatchId, Svg};

    #[test]
    fn a_career_has_a_team_and_a_day() {
        let content = moba::Content {
            roles: BTreeMap::new(),
            players: BTreeMap::new(),
        };
        let mut save = OneTeam::us(Some(Svg("<svg/>".to_owned())), content);
        let expected = Career {
            team: TeamSummary {
                id: "team:us".to_owned(),
                name: "Us".to_owned(),
                logo: Some("<svg/>".to_owned()),
            },
            today: "2027-02-10".to_owned(),
            has_match_today: false,
            league: None,
        };
        assert_eq!(career(&mut save), Ok(expected));
    }

    #[test]
    fn a_career_says_how_the_league_goes() {
        let place = |day: &str, games: &[Game<'_>]| {
            let mut save = save(cup(TEAMS), games).on(day);
            let league = career(&mut save).unwrap().league.unwrap();
            assert_eq!(league.tournament.name, "Cup");
            league.place
        };
        assert_eq!(place("2027-01-23", &GAMES), Some(3));
        // The teams are known, but nobody has played.
        assert_eq!(place("2027-01-23", &GAMES[2..]), None);
        // The next stage is for other teams, and nobody knows them yet.
        assert_eq!(place("2027-03-06", &GAMES), None);
    }

    #[test]
    fn a_career_says_whether_the_team_plays_today() {
        let mut save = save(cup(TEAMS), &GAMES);
        let game = |first: &str| DueMatch {
            id: MatchId {
                tournament: "tournament:cup".parse().unwrap(),
                split: key("one"),
                stage: key("all"),
                season: 1,
                number: 3,
            },
            game: Match {
                date: "2027-01-23".parse().unwrap(),
                best_of: BestOf::new(1).unwrap(),
                teams: (first.parse().unwrap(), "team:strong".parse().unwrap()),
            },
        };
        save.due = vec![game("team:weak")];
        assert!(!career(&mut save).unwrap().has_match_today);
        save.due = vec![game("team:us")];
        assert!(career(&mut save).unwrap().has_match_today);
    }

    #[test]
    fn a_damaged_save_has_no_career() {
        assert_eq!(career(&mut Broken), Err(broken()));
    }
}
