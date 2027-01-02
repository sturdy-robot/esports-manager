// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::BTreeMap;

use domain::{Date, Elsewhere, Entrants, Key, Play, Pool, Split, Stage, TournamentId};
use serde::Serialize;
use specta::Type;

use crate::bracket::{self, BracketView};
use crate::calendar::Calendar;
use crate::draw::{final_places, of_stage, with_arrivals};
use crate::round_robin::RoundRobinView;
use crate::tournaments::{split_on, stage_on};
use crate::{
    BrokenSave, KeptMatch, KeptTournament, Now, Save, SplitSummary, TeamSummary, TournamentSummary,
};

/// One tournament, as its page shows it. It has the stages of one split.
#[derive(Debug, PartialEq, Eq, Serialize, Type)]
pub struct TournamentPage {
    /// The tournament.
    pub tournament: TournamentSummary,
    /// The name of its region. An international event has none.
    pub region: Option<String>,
    /// Every team, by its id.
    pub teams: BTreeMap<String, TeamSummary>,
    /// The id of the user's team, which may play somewhere else.
    pub yours: String,
    /// The day it is in the game.
    pub today: String,
    /// The parts of its year, in order.
    pub splits: Vec<SplitSummary>,
    /// The key of the split that the page shows.
    pub split: String,
    /// The stages of that split, in order.
    pub stages: Vec<StageView>,
    /// The key of the stage in progress, or of the next one.
    pub stage: String,
}

/// A stage of a split.
#[derive(Debug, PartialEq, Eq, Serialize, Type)]
pub struct StageView {
    /// Its key, such as `regular`.
    pub key: String,
    /// What people call it.
    pub name: String,
    /// Its first day.
    pub starts: String,
    /// Its last day.
    pub ends: String,
    /// Whether every team plays in it. The teams of other stages come from an
    /// earlier one.
    pub every_team: bool,
    /// The table and the matches of a round robin. A bracket has none.
    pub round_robin: Option<RoundRobinView>,
    /// The matches of a bracket, once the calendar of the split is out.
    pub bracket: Option<BracketView>,
}

/// Shows one tournament, or nothing if there is none with this id. Without a
/// split, it shows the one in progress or the next one.
///
/// # Errors
///
/// Returns an error if the save is damaged.
pub fn tournament_page(
    save: &mut impl Save,
    id: &str,
    split: Option<&str>,
) -> Result<Option<TournamentPage>, BrokenSave> {
    match id.parse() {
        Ok(id) => page_before(save, &id, split, None),
        Err(_) => Ok(None),
    }
}

/// Shows one tournament. Results from a day on can be hidden, to see how it was
/// before.
pub(crate) fn page_before(
    save: &mut impl Save,
    id: &TournamentId,
    split: Option<&str>,
    hidden_from: Option<Date>,
) -> Result<Option<TournamentPage>, BrokenSave> {
    let now = save.now()?;
    let Some(kept) = save.tournament(id)? else {
        return Ok(None);
    };
    let splits = &kept.tournament.splits;
    let chosen = match split {
        Some(wanted) => splits.iter().find(|(key, _)| key.to_string() == wanted),
        None => split_on(&kept.tournament, now.today),
    };
    let Some((key, split)) = chosen else {
        return Ok(None);
    };
    let mut matches = save.matches(id, key)?;
    if let Some(day) = hidden_from {
        let hidden = matches.iter_mut().filter(|one| one.game.date >= day);
        hidden.for_each(|one| one.score = None);
    }
    let mut teams = BTreeMap::new();
    for team in with_arrivals(kept.tournament.teams.as_slice(), &matches) {
        let (data, logo) = save.team(&team)?;
        let summary = TeamSummary::new(&team, &data, logo.as_ref());
        teams.insert(team.to_string(), summary);
    }
    let shown = Shown {
        id,
        key,
        split,
        elsewhere: &Calendar::open(save)?.elsewhere(save, &split.stages)?,
        matches: &matches,
    };
    Ok(shown.page(&kept, teams, &now))
}

impl TournamentPage {
    /// The place of the user's team in the stage that the page opens with.
    pub(crate) fn own_place(&self) -> Option<u32> {
        let stage = self.stages.iter().find(|stage| stage.key == self.stage)?;
        stage.round_robin.as_ref()?.place(&self.yours)
    }

    /// The name of the bracket in which the user's team still plays.
    pub(crate) fn own_bracket(&self) -> Option<&str> {
        let plays = |stage: &&StageView| {
            let bracket = stage.bracket.as_ref();
            bracket.is_some_and(|bracket| bracket.is_waiting_for(&self.yours))
        };
        let stage = self.stages.iter().find(plays);
        stage.map(|stage| &*stage.name)
    }
}

/// The split that the page shows.
struct Shown<'a> {
    id: &'a TournamentId,
    key: &'a Key,
    split: &'a Split,
    /// Who finished where in the splits that it takes teams from.
    elsewhere: &'a Elsewhere,
    matches: &'a [KeptMatch],
}

impl Shown<'_> {
    fn page(
        &self,
        kept: &KeptTournament,
        teams: BTreeMap<String, TeamSummary>,
        now: &Now,
    ) -> Option<TournamentPage> {
        let KeptTournament {
            tournament,
            region,
            logo,
        } = kept;
        let (stage, _) = stage_on(self.split, now.today)?;
        let pool = Pool {
            everyone: tournament.teams.as_slice(),
            elsewhere: self.elsewhere,
        };
        let stages = self.split.stages.all().iter();
        Some(TournamentPage {
            tournament: TournamentSummary::new(self.id, tournament, logo.clone()),
            region: region.as_ref().map(|region| region.name.to_string()),
            teams,
            yours: now.team.to_string(),
            today: now.today.to_string(),
            splits: tournament
                .splits
                .iter()
                .filter_map(|(key, split)| SplitSummary::new(key, split))
                .collect(),
            split: self.key.to_string(),
            stages: stages
                .filter_map(|(key, stage)| self.stage(key, stage, pool))
                .collect(),
            stage: stage.to_string(),
        })
    }

    fn stage(&self, key: &Key, stage: &Stage, pool: Pool<'_>) -> Option<StageView> {
        let span = self.split.stages.span(key)?;
        let matches = of_stage(self.matches, key);
        let stages = &self.split.stages;
        let round_robin = match &stage.play {
            Play::RoundRobin(round_robin) => {
                let view = RoundRobinView::new(round_robin, stages, key, pool.everyone, &matches);
                Some(view)
            }
            Play::Bracket(_) => None,
        };
        let bracket = match &stage.play {
            Play::Bracket(bracket) if !self.matches.is_empty() => {
                let places = final_places(stages, pool, self.matches);
                let stage = bracket::Stage {
                    bracket,
                    stages,
                    key,
                    teams: stages.entrants(key, pool, &places),
                    matches: &matches,
                };
                Some(stage.view())
            }
            Play::Bracket(_) | Play::RoundRobin(_) => None,
        };
        Some(StageView {
            key: key.to_string(),
            name: stage.name.to_string(),
            starts: span.starts.to_string(),
            ends: span.ends.to_string(),
            every_team: matches!(stage.entrants, Entrants::Everyone),
            round_robin,
            bracket,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::tournament_page;
    use crate::save::fake::{Broken, broken};
    use crate::test_world::cup;
    use crate::test_world::played_cup::{GAMES, TEAMS, page, save};

    #[test]
    fn a_page_has_every_team_and_split() {
        let page = page(cup(TEAMS), &GAMES);
        assert_eq!(page.tournament.name, "Cup");
        assert_eq!(page.region.as_deref(), Some("Brazil"));
        assert_eq!(page.teams.keys().collect::<Vec<_>>(), {
            let mut teams = TEAMS;
            teams.sort_unstable();
            teams
        });
        assert_eq!(page.teams["team:us"].name, "Us");
        assert_eq!(page.yours, "team:us");
        assert_eq!(page.today, "2027-01-23");
        let splits: Vec<&str> = page.splits.iter().map(|split| &*split.key).collect();
        assert_eq!(
            (splits, &*page.split, &*page.stage),
            (vec!["one", "two"], "one", "all")
        );
        let stages = page.stages.iter().map(|stage| {
            let kind = (stage.every_team, stage.round_robin.is_some());
            (&*stage.name, &*stage.starts, &*stage.ends, kind)
        });
        let expected = [
            ("All", "2027-01-16", "2027-01-30", (true, true)),
            ("Best", "2027-03-06", "2027-03-06", (false, true)),
            ("Final", "2027-03-20", "2027-03-20", (false, false)),
        ];
        assert_eq!(stages.collect::<Vec<_>>(), expected);
    }

    #[test]
    fn a_page_shows_another_split_when_asked() {
        let mut save = save(cup(TEAMS), &[]);
        let mut page = |split| tournament_page(&mut save, "tournament:cup", Some(split)).unwrap();
        let two = page("two").unwrap();
        assert_eq!(two.split, "two");
        // Nothing of it is drawn yet.
        assert!(two.stages.iter().all(|stage| stage.bracket.is_none()));
        assert_eq!(page("three"), None);
    }

    #[test]
    fn a_tournament_that_is_not_there_has_no_page() {
        let mut save = save(cup(TEAMS), &[]);
        for id in ["tournament:none", "cup"] {
            assert_eq!(tournament_page(&mut save, id, None), Ok(None));
        }
        let broken_page = tournament_page(&mut Broken, "tournament:cup", None);
        assert_eq!(broken_page, Err(broken()));
    }
}
