// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The matches of the user's own team.

use std::collections::BTreeSet;

use domain::{Date, Effect, TeamId};
use moba::Member;
use serde::Serialize;
use specta::Type;

use crate::image::addresses;
use crate::tournament_page::page_before;
use crate::{
    BrokenSave, GenreContent, HiddenOvr, MatchDayView, MatchView, Now, OvrRange, Pictures,
    RoleSummary, RoundRobinView, Save, TeamSummary, TournamentPage, TournamentSummary,
};

/// A match of the user's team.
#[derive(Debug, PartialEq, Eq, Serialize, Type)]
pub struct OwnMatch {
    /// Where it counts.
    pub tournament: TournamentSummary,
    /// Which match day it is, from 1.
    pub match_day: u32,
    /// The day, such as `2027-01-31`.
    pub day: String,
    /// The hour it starts, such as 13.
    pub hour: u8,
    /// How long it is.
    pub best_of: u8,
    /// The user's team.
    pub us: MatchSide,
    /// The other team.
    pub them: MatchSide,
    /// How many games each won, the user's team first, if it is over.
    pub score: Option<(u8, u8)>,
}

/// A team in a match, and how it is doing in the tournament.
#[derive(Debug, PartialEq, Eq, Serialize, Type)]
pub struct MatchSide {
    /// The team.
    pub team: TeamSummary,
    /// Its place in the table. Before the first match, it has none.
    pub place: Option<u32>,
    /// How many matches it won.
    pub won: u32,
    /// How many matches it lost.
    pub lost: u32,
    /// Whether it won each of its last five matches, from the oldest.
    pub last: Vec<bool>,
}

/// Today's match of the user's team, before or after it is played.
#[derive(Debug, PartialEq, Eq, Serialize, Type)]
pub struct MatchToday {
    /// The match, with each team as it is now.
    pub game: OwnMatch,
    /// The place of the user's team when the day started.
    pub place_before: Option<u32>,
    /// The other team's starters, in the order of the roles.
    pub rivals: Vec<Rival>,
}

/// A player of another team.
#[derive(Debug, PartialEq, Eq, Serialize, Type)]
pub struct Rival {
    /// Their id, such as `player:pavio`.
    pub id: String,
    /// The name everyone knows them by.
    pub nickname: String,
    /// The role they play.
    pub role: RoleSummary,
    /// How good they may be, as far as the user knows.
    pub ovr: OvrRange,
}

/// Shows the first match that the user's team still has to play, if its
/// calendar has one.
///
/// # Errors
///
/// Returns an error if the save is damaged.
pub fn next_match(save: &mut impl Save) -> Result<Option<OwnMatch>, BrokenSave> {
    let page = own_page(save, None)?;
    Ok(page.and_then(|page| OwnMatch::find(&page, |_, game| game.score.is_none())))
}

/// Shows today's match of the user's team, if there is one.
///
/// # Errors
///
/// Returns an error if the save is damaged.
pub fn match_today(save: &mut impl Save) -> Result<Option<MatchToday>, BrokenSave> {
    let Now { today, .. } = save.now()?;
    let Some((game, them)) = game_today(save, None)? else {
        return Ok(None);
    };
    let morning = game_today(save, Some(today))?;
    Ok(Some(MatchToday {
        game,
        place_before: morning.and_then(|(game, _)| game.us.place),
        rivals: rivals(save, &them)?,
    }))
}

/// The pictures of the players that the user's team meets today.
///
/// # Errors
///
/// Returns an error if the save is damaged.
pub fn rival_pictures(save: &mut impl Save) -> Result<Pictures, BrokenSave> {
    match game_today(save, None)? {
        Some((_, them)) => Ok(addresses(&save.pictures_of(&them)?)),
        None => Ok(Pictures::new()),
    }
}

/// The page of the league that the user's team plays in. Results from a day on
/// can be hidden, to see how it was before.
pub(crate) fn own_page(
    save: &mut impl Save,
    hidden_from: Option<Date>,
) -> Result<Option<TournamentPage>, BrokenSave> {
    let Now { team, .. } = save.now()?;
    let league = save.tournaments()?.into_iter().find(|(_, kept)| {
        kept.region.is_some() && kept.tournament.teams.as_slice().contains(&team)
    });
    match league {
        Some((id, _)) => page_before(save, &id, None, hidden_from),
        None => Ok(None),
    }
}

/// Today's match of the user's team, and the id of the other one.
fn game_today(
    save: &mut impl Save,
    hidden_from: Option<Date>,
) -> Result<Option<(OwnMatch, TeamId)>, BrokenSave> {
    let today = save.now()?.today.to_string();
    let page = own_page(save, hidden_from)?;
    let game = page.and_then(|page| OwnMatch::find(&page, |day, _| day.day == today));
    Ok(game.and_then(|game| {
        let them = game.them.team.id.parse().ok()?;
        Some((game, them))
    }))
}

fn rivals(save: &mut impl Save, team: &TeamId) -> Result<Vec<Rival>, BrokenSave> {
    let effects = save.effects()?;
    let GenreContent::Moba(content) = save.players_of(team)?;
    let line_up = content.best_line_up(team);
    Ok(line_up
        .starters
        .iter()
        .map(|member| rival(member, &effects))
        .collect())
}

fn rival(member: &Member<'_>, effects: &BTreeSet<Effect>) -> Rival {
    let id = member.id.to_string();
    Rival {
        ovr: HiddenOvr::new(member.ovr, &id).known_with(effects),
        id,
        nickname: member.player.person.nickname.to_string(),
        role: RoleSummary::new(member),
    }
}

impl OwnMatch {
    /// The first match of the user's team that is wanted.
    fn find(
        page: &TournamentPage,
        is_wanted: impl Fn(&MatchDayView, &MatchView) -> bool,
    ) -> Option<Self> {
        let is_ours = |game: &MatchView| [&game.first, &game.second].contains(&&page.yours);
        page.stages
            .iter()
            .filter_map(|stage| stage.round_robin.as_ref())
            .flat_map(|round| round.days.iter().map(move |day| (round, day)))
            .flat_map(|(round, day)| day.matches.iter().map(move |game| (round, day, game)))
            .find(|(_, day, game)| is_ours(game) && is_wanted(day, game))
            .and_then(|(round, day, game)| Self::new(page, round, day, game))
    }

    fn new(
        page: &TournamentPage,
        round: &RoundRobinView,
        day: &MatchDayView,
        game: &MatchView,
    ) -> Option<Self> {
        let is_first = game.first == page.yours;
        let (us, them, score) = if is_first {
            (&game.first, &game.second, game.score)
        } else {
            let swapped = game.score.map(|(first, second)| (second, first));
            (&game.second, &game.first, swapped)
        };
        Some(Self {
            tournament: page.tournament.clone(),
            match_day: day.number,
            day: day.day.clone(),
            hour: game.hour,
            best_of: round.best_of,
            us: MatchSide::new(page, round, us)?,
            them: MatchSide::new(page, round, them)?,
            score,
        })
    }
}

impl MatchSide {
    fn new(page: &TournamentPage, round: &RoundRobinView, team: &str) -> Option<Self> {
        let line = round.line(team)?;
        Some(Self {
            team: page.teams.get(team)?.clone(),
            place: round.place(team),
            won: line.won,
            lost: line.lost,
            last: line.last.clone(),
        })
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use domain::{Effect, Line};

    use super::{MatchToday, OwnMatch, match_today, next_match, rival_pictures};
    use crate::save::fake::{Broken, OneTeam, broken};
    use crate::test_world::played_cup::{Game, TEAMS, save};
    use crate::test_world::{content, cup, player};
    use crate::{Image, ImageFormat, OvrRange};

    /// On the day of the second match, before or after it.
    const fn games(score: Option<(u8, u8)>) -> [Game<'static>; 4] {
        [
            ("2027-01-16", "team:strong", "team:weak", Some((1, 0))),
            ("2027-01-16", "team:strong", "team:us", Some((1, 0))),
            ("2027-01-23", "team:weak", "team:us", score),
            ("2027-01-30", "team:us", "team:strong", None),
        ]
    }

    fn on_match_day(score: Option<(u8, u8)>) -> OneTeam {
        save(cup(TEAMS), &games(score))
    }

    fn today(score: Option<(u8, u8)>) -> MatchToday {
        match_today(&mut on_match_day(score)).unwrap().unwrap()
    }

    fn sides(game: &OwnMatch) -> [(&str, Option<u32>, u32, u32); 2] {
        [&game.us, &game.them].map(|side| (&*side.team.id, side.place, side.won, side.lost))
    }

    // spec: MTCH-007
    #[test]
    fn the_match_today_is_the_next_one_until_it_is_played() {
        let next = |score| next_match(&mut on_match_day(score)).unwrap().unwrap();
        let today = next(None);
        assert_eq!((&*today.day, today.match_day), ("2027-01-23", 2));
        assert_eq!((today.hour, today.best_of), (13, 3));
        assert_eq!(today.tournament.name, "Cup");
        assert_eq!(today.score, None);
        assert_eq!(next(Some((0, 1))).day, "2027-01-30");
    }

    #[test]
    fn the_users_team_comes_first() {
        let game = today(Some((0, 1))).game;
        assert_eq!(game.score, Some((1, 0)));
        let expected = [("team:us", Some(2), 1, 1), ("team:weak", Some(3), 0, 2)];
        assert_eq!(sides(&game), expected);
        assert_eq!(game.us.last, [false, true]);

        let mut home = on_match_day(Some((0, 1))).on("2027-01-30");
        let game = match_today(&mut home).unwrap().unwrap().game;
        assert_eq!((&*game.us.team.id, game.score), ("team:us", None));
    }

    #[test]
    fn a_result_shows_the_place_before_it() {
        let lost = today(Some((1, 0)));
        assert_eq!((lost.place_before, lost.game.us.place), (Some(2), Some(3)));
        let won = today(Some((0, 1)));
        assert_eq!((won.place_before, won.game.us.place), (Some(2), Some(2)));
    }

    #[test]
    fn nobody_has_a_place_before_the_first_match() {
        let mut first = save(cup(TEAMS), &[("2027-01-23", "team:us", "team:weak", None)]);
        let today = match_today(&mut first).unwrap().unwrap();
        assert_eq!(today.place_before, None);
        assert_eq!((today.game.us.place, today.game.them.place), (None, None));
    }

    // spec: PLYR-003
    // spec: GAME-017
    #[test]
    fn rivals_are_ranges_that_an_analyst_sees_closer() {
        let players = || {
            content([
                ("player:ana", player("Ana", "2006-03-14", "team:us", 80)),
                ("player:bia", player("Bia", "2006-03-14", "team:weak", 70)),
            ])
        };
        let ovr = |effects: BTreeSet<Effect>| -> OvrRange {
            let mut save = on_match_day(None).with(players());
            save.effects = effects;
            let rivals = match_today(&mut save).unwrap().unwrap().rivals;
            let names: Vec<_> = rivals.iter().map(|rival| &*rival.nickname).collect();
            assert_eq!(names, ["Bia"]);
            assert_eq!(rivals[0].role.name, "Mid");
            rivals[0].ovr
        };
        let usual = ovr([Effect::LessTrust].into());
        let close = ovr([Effect::CloseRivalRanges].into());
        assert_eq!((usual.most - usual.least, close.most - close.least), (4, 2));
        assert!((usual.least..=usual.most).contains(&70));
        assert!((close.least..=close.most).contains(&70));
    }

    #[test]
    fn rivals_have_their_pictures_on_match_day() {
        let pictures = |day: &str| {
            let mut save = on_match_day(None).on(day);
            let image = Image {
                format: ImageFormat::Png,
                bytes: b"hi".to_vec(),
            };
            save.rival_pictures = [("player:bia".parse().unwrap(), image)].into();
            rival_pictures(&mut save).unwrap()
        };
        let bia = pictures("2027-01-23");
        assert_eq!(bia["player:bia"], "data:image/png;base64,aGk=");
        assert!(pictures("2027-01-24").is_empty());
    }

    #[test]
    fn a_team_can_be_without_a_match() {
        let mut free = on_match_day(None).on("2027-01-24");
        assert_eq!(match_today(&mut free), Ok(None));
        let mut over = save(cup(TEAMS), &games(Some((1, 0)))[..3]);
        assert_eq!(next_match(&mut over), Ok(None));
        let mut alone = OneTeam::us(None, content([]));
        assert_eq!(next_match(&mut alone), Ok(None));
        assert_eq!(match_today(&mut alone), Ok(None));
    }

    #[test]
    fn a_league_has_a_region_and_the_users_team() {
        let mut save = on_match_day(None);
        let league = save.tournaments.values().next().unwrap().clone();
        let mut event = league.clone();
        event.region = None;
        event.tournament.name = Line::new("Event").unwrap();
        let mut other = league;
        other.tournament = cup(["team:strong", "team:weak", "team:new"]);
        other.tournament.name = Line::new("Other").unwrap();
        // Both come before the cup.
        for (id, kept) in [("tournament:a", event), ("tournament:b", other)] {
            save.tournaments.insert(id.parse().unwrap(), kept);
        }
        let game = next_match(&mut save).unwrap().unwrap();
        assert_eq!(game.tournament.name, "Cup");
    }

    #[test]
    fn a_damaged_save_has_no_matches() {
        assert_eq!(next_match(&mut Broken), Err(broken()));
        assert_eq!(match_today(&mut Broken), Err(broken()));
        assert_eq!(rival_pictures(&mut Broken), Err(broken()));
    }
}
