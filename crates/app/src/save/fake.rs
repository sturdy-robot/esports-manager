// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Saves for tests.

use std::collections::{BTreeMap, BTreeSet};

use domain::{
    Date, Effect, Key, Match, Morale, Name, Personality, PlayerId, Score, Seasons, Tag, Team,
    TeamId, TeamList, Tournament, TournamentId, Trait, Trust,
};

use super::{BrokenSave, KeptMatch, KeptTournament, Now, Save};
use crate::{
    DueMatch, FIRST_SEASON, GameRecords, GenreContent, Image, KeptArticle, KeptTalk, KeptTaunt,
    MatchId, News, NewsChoices, Svg,
};

/// The first season of every test, as in the base world.
const FIRST_DAY: &str = "2027-01-04";

fn seasons() -> Seasons {
    Seasons::new(FIRST_DAY.parse().unwrap())
}

/// Ambition, loyalty, temper, work ethic, ego and sociability.
pub(crate) fn personality(values: [i64; 6]) -> Personality {
    let value = |index: usize| Trait::new(values[index]).unwrap();
    Personality {
        ambition: value(0),
        loyalty: value(1),
        temper: value(2),
        work_ethic: value(3),
        ego: value(4),
        sociability: value(5),
    }
}

/// A save with one team.
pub(crate) struct OneTeam {
    pub(crate) now: Now,
    pub(crate) seed: u64,
    /// None, until a test adds some.
    pub(crate) effects: BTreeSet<Effect>,
    team: Team,
    logo: Option<Svg>,
    pub(crate) content: moba::Content,
    /// None, until a test adds some.
    pub(crate) pictures: BTreeMap<PlayerId, Image>,
    /// The pictures of every other team.
    pub(crate) rival_pictures: BTreeMap<PlayerId, Image>,
    /// The teams that it plays against. None, until a test adds some.
    pub(crate) rivals: BTreeMap<TeamId, Team>,
    /// Everyone is okay, until a test changes it.
    pub(crate) morale: BTreeMap<PlayerId, Morale>,
    /// Everyone is at the start, until a test changes it.
    pub(crate) trust: BTreeMap<PlayerId, Trust>,
    /// Someone who isn't here has 50 everywhere.
    pub(crate) personalities: BTreeMap<PlayerId, Personality>,
    pub(crate) talks: Vec<KeptTalk>,
    /// The results of every team. The newest comes first.
    pub(crate) results: Vec<(Match, Score)>,
    pub(crate) games: Vec<(MatchId, GameRecords)>,
    /// With the teams and the days of the first season.
    pub(crate) tournaments: BTreeMap<TournamentId, KeptTournament>,
    /// The teams of later seasons.
    pub(crate) teams: BTreeMap<(TournamentId, u16), TeamList>,
    /// The matches of every split in the first season. Two tournaments of a test
    /// have different splits.
    pub(crate) matches: BTreeMap<Key, Vec<KeptMatch>>,
    /// The matches of later seasons.
    pub(crate) later: BTreeMap<(TournamentId, Key, u16), Vec<KeptMatch>>,
    /// What nobody has played yet. None, until a test adds some.
    pub(crate) due: Vec<DueMatch>,
    /// Who provoked whom. The oldest comes first.
    pub(crate) taunts: Vec<KeptTaunt>,
    /// Nothing, until a test adds some.
    pub(crate) news: NewsChoices,
    /// What the news is made of, and what it wrote. The oldest comes first.
    pub(crate) archive: (News, Vec<KeptArticle>),
}

impl OneTeam {
    /// A tournament as it is in this season.
    fn in_season(&self, id: &TournamentId, kept: &KeptTournament) -> KeptTournament {
        let (seasons, tournament) = (seasons(), kept.tournament.clone());
        let season = seasons.on(self.now.today);
        let teams = self.teams.get(&(id.clone(), season));
        KeptTournament {
            tournament: Tournament {
                teams: teams.unwrap_or(&tournament.teams).clone(),
                ..tournament.moved(seasons.weeks_to(season))
            },
            ..kept.clone()
        }
    }

    pub(crate) fn on(self, today: &str) -> Self {
        let today = today.parse().unwrap();
        let now = Now { today, ..self.now };
        Self { now, ..self }
    }

    pub(crate) fn with(self, content: moba::Content) -> Self {
        Self { content, ..self }
    }

    /// The user's team, on the day in the approved pictures.
    pub(crate) fn us(logo: Option<Svg>, content: moba::Content) -> Self {
        Self {
            now: Now {
                today: "2027-02-10".parse().unwrap(),
                team: "team:us".parse().unwrap(),
            },
            seed: 7,
            effects: BTreeSet::new(),
            team: Team {
                name: Name::new("Us").unwrap(),
                tag: Tag::new("US").unwrap(),
                region: "region:brazil".parse().unwrap(),
                colour: None,
                genders: domain::WordGenders::default(),
            },
            logo,
            content,
            pictures: BTreeMap::new(),
            rival_pictures: BTreeMap::new(),
            rivals: BTreeMap::new(),
            morale: BTreeMap::new(),
            trust: BTreeMap::new(),
            personalities: BTreeMap::new(),
            talks: Vec::new(),
            results: Vec::new(),
            games: Vec::new(),
            tournaments: BTreeMap::new(),
            teams: BTreeMap::new(),
            matches: BTreeMap::new(),
            later: BTreeMap::new(),
            due: Vec::new(),
            taunts: Vec::new(),
            news: NewsChoices::default(),
            archive: (News::default(), Vec::new()),
        }
    }
}

impl Save for OneTeam {
    fn now(&mut self) -> Result<Now, BrokenSave> {
        Ok(self.now.clone())
    }

    fn seasons(&mut self) -> Result<Seasons, BrokenSave> {
        Ok(seasons())
    }

    fn seed(&mut self) -> Result<u64, BrokenSave> {
        Ok(self.seed)
    }

    fn effects(&mut self) -> Result<BTreeSet<Effect>, BrokenSave> {
        Ok(self.effects.clone())
    }

    fn team(&mut self, id: &TeamId) -> Result<(Team, Option<Svg>), BrokenSave> {
        if let Some(rival) = self.rivals.get(id) {
            return Ok((rival.clone(), None));
        }
        assert_eq!(*id, self.now.team);
        Ok((self.team.clone(), self.logo.clone()))
    }

    fn players_of(&mut self, team: &TeamId) -> Result<GenreContent, BrokenSave> {
        assert!(*team == self.now.team || self.rivals.contains_key(team));
        Ok(GenreContent::Moba(self.content.clone()))
    }

    fn pictures_of(&mut self, team: &TeamId) -> Result<BTreeMap<PlayerId, Image>, BrokenSave> {
        let is_ours = *team == self.now.team;
        let pictures = if is_ours {
            &self.pictures
        } else {
            &self.rival_pictures
        };
        Ok(pictures.clone())
    }

    fn morale(&mut self) -> Result<BTreeMap<PlayerId, Morale>, BrokenSave> {
        Ok(self.morale.clone())
    }

    fn trust(&mut self) -> Result<BTreeMap<PlayerId, Trust>, BrokenSave> {
        Ok(self.trust.clone())
    }

    fn personality(&mut self, player: &PlayerId) -> Result<Personality, BrokenSave> {
        let known = self.personalities.get(player).copied();
        Ok(known.unwrap_or_else(|| personality([50; 6])))
    }

    fn talks(&mut self) -> Result<Vec<KeptTalk>, BrokenSave> {
        Ok(self.talks.clone())
    }

    fn last_results(&mut self, team: &TeamId, most: u8) -> Result<Vec<(Match, Score)>, BrokenSave> {
        let of_team = |(game, _): &&(Match, Score)| [&game.teams.0, &game.teams.1].contains(&team);
        let results = self.results.iter().filter(of_team);
        Ok(results.take(most.into()).cloned().collect())
    }

    fn games(&mut self, id: &MatchId) -> Result<GameRecords, BrokenSave> {
        let of = self.games.iter().find(|(of, _)| of == id);
        Ok(of.map_or(GameRecords::Moba(Vec::new()), |(_, games)| games.clone()))
    }

    fn season_games(
        &mut self,
        tournament: &TournamentId,
        season: u16,
    ) -> Result<Vec<GameRecords>, BrokenSave> {
        let all = self.games.iter();
        let own = all.filter(|(of, _)| (&of.tournament, of.season) == (tournament, season));
        Ok(own.map(|(_, games)| games.clone()).collect())
    }

    fn tournaments(&mut self) -> Result<BTreeMap<TournamentId, KeptTournament>, BrokenSave> {
        let all = self.tournaments.iter();
        Ok(all
            .map(|(id, kept)| (id.clone(), self.in_season(id, kept)))
            .collect())
    }

    fn tournament(&mut self, id: &TournamentId) -> Result<Option<KeptTournament>, BrokenSave> {
        let kept = self.tournaments.get(id);
        Ok(kept.map(|kept| self.in_season(id, kept)))
    }

    fn season_matches(
        &mut self,
        id: &TournamentId,
        split: &Key,
        season: u16,
    ) -> Result<Vec<KeptMatch>, BrokenSave> {
        let matches = if season == FIRST_SEASON {
            self.matches.get(split)
        } else {
            self.later.get(&(id.clone(), split.clone(), season))
        };
        Ok(matches.cloned().unwrap_or_default())
    }

    fn due_on(&mut self, day: Date) -> Result<Vec<DueMatch>, BrokenSave> {
        let due = self.due.iter().filter(|due| due.game.date == day);
        Ok(due.cloned().collect())
    }

    fn next_match_day(&mut self, team: &TeamId) -> Result<Option<Date>, BrokenSave> {
        let games = self.due.iter().map(|due| &due.game);
        let own = games.filter(|game| [&game.teams.0, &game.teams.1].contains(&team));
        Ok(own.map(|game| game.date).min())
    }

    fn taunts(&mut self, since: Date) -> Result<Vec<KeptTaunt>, BrokenSave> {
        let recent = self.taunts.iter().filter(|one| one.day >= since);
        Ok(recent.cloned().collect())
    }

    fn news_choices(&mut self) -> Result<NewsChoices, BrokenSave> {
        Ok(self.news.clone())
    }
}

/// A save that is damaged everywhere.
pub(crate) struct Broken;

pub(crate) fn broken() -> BrokenSave {
    BrokenSave {
        detail: "no such table".to_owned(),
    }
}

impl Save for Broken {
    fn now(&mut self) -> Result<Now, BrokenSave> {
        Err(broken())
    }

    fn seasons(&mut self) -> Result<Seasons, BrokenSave> {
        Err(broken())
    }

    fn seed(&mut self) -> Result<u64, BrokenSave> {
        Err(broken())
    }

    fn effects(&mut self) -> Result<BTreeSet<Effect>, BrokenSave> {
        Err(broken())
    }

    fn team(&mut self, _: &TeamId) -> Result<(Team, Option<Svg>), BrokenSave> {
        Err(broken())
    }

    fn players_of(&mut self, _: &TeamId) -> Result<GenreContent, BrokenSave> {
        Err(broken())
    }

    fn pictures_of(&mut self, _: &TeamId) -> Result<BTreeMap<PlayerId, Image>, BrokenSave> {
        Err(broken())
    }

    fn morale(&mut self) -> Result<BTreeMap<PlayerId, Morale>, BrokenSave> {
        Err(broken())
    }

    fn trust(&mut self) -> Result<BTreeMap<PlayerId, Trust>, BrokenSave> {
        Err(broken())
    }

    fn personality(&mut self, _: &PlayerId) -> Result<Personality, BrokenSave> {
        Err(broken())
    }

    fn talks(&mut self) -> Result<Vec<KeptTalk>, BrokenSave> {
        Err(broken())
    }

    fn last_results(&mut self, _: &TeamId, _: u8) -> Result<Vec<(Match, Score)>, BrokenSave> {
        Err(broken())
    }

    fn games(&mut self, _: &MatchId) -> Result<GameRecords, BrokenSave> {
        Err(broken())
    }

    fn season_games(&mut self, _: &TournamentId, _: u16) -> Result<Vec<GameRecords>, BrokenSave> {
        Err(broken())
    }

    fn tournaments(&mut self) -> Result<BTreeMap<TournamentId, KeptTournament>, BrokenSave> {
        Err(broken())
    }

    fn tournament(&mut self, _: &TournamentId) -> Result<Option<KeptTournament>, BrokenSave> {
        Err(broken())
    }

    fn season_matches(
        &mut self,
        _: &TournamentId,
        _: &Key,
        _: u16,
    ) -> Result<Vec<KeptMatch>, BrokenSave> {
        Err(broken())
    }

    fn due_on(&mut self, _: Date) -> Result<Vec<DueMatch>, BrokenSave> {
        Err(broken())
    }

    fn next_match_day(&mut self, _: &TeamId) -> Result<Option<Date>, BrokenSave> {
        Err(broken())
    }
    fn taunts(&mut self, _: Date) -> Result<Vec<KeptTaunt>, BrokenSave> {
        Err(broken())
    }

    fn news_choices(&mut self) -> Result<NewsChoices, BrokenSave> {
        Err(broken())
    }
}
