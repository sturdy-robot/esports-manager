// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! A career that is only in memory. It keeps the same things as a save, but no news.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

use app::{
    BrokenSave, DueMatch, FIRST_SEASON, GameRecords, GenreContent, Image, KeptMatch, KeptTalk,
    KeptTaunt, KeptTournament, MatchId, NewSeason, NewsChoices, NotMoved, Now, Plan, PlayedMatch,
    Save, Seasons, Step, Svg, Timeline, World, first_characters, first_draws,
};
use domain::{
    Date, Effect, Key, Listener, Match, Morale, Personality, PlayerId, Score, Team, TeamId,
    TeamList, Tournament, TournamentId, Trust,
};

pub(crate) struct Memory(pub(crate) RefCell<Kept>);

pub(crate) struct Kept {
    world: World,
    seed: u64,
    now: Now,
    characters: BTreeMap<PlayerId, Listener>,
    morale: BTreeMap<PlayerId, Morale>,
    talks: Vec<KeptTalk>,
    /// The teams of each tournament in each season.
    teams: BTreeMap<(TournamentId, u16), TeamList>,
    /// In the order in which they became known.
    pub(crate) matches: Vec<(DueMatch, Option<Score>)>,
    games: Vec<(MatchId, GameRecords)>,
}

impl Memory {
    /// A career that begins on the first day for a new team.
    pub(crate) fn begin(world: World, team: &str, seed: u64) -> Self {
        let now = Now {
            today: world.start.season(),
            team: team.parse().unwrap(),
        };
        let tournaments = world.tournaments.iter();
        let teams = tournaments.map(|(id, one)| ((id.clone(), FIRST_SEASON), one.teams.clone()));
        let draws = first_draws(&world, seed).into_iter();
        Self(RefCell::new(Kept {
            seed,
            characters: first_characters(&world, &BTreeSet::new(), &now, seed),
            morale: BTreeMap::new(),
            talks: Vec::new(),
            teams: teams.collect(),
            matches: draws.map(|due| (due, None)).collect(),
            games: Vec::new(),
            world,
            now,
        }))
    }
}

impl Timeline for Memory {
    fn advance(&self, plan: Plan<'_>) -> Result<(), NotMoved> {
        let mut kept = self.0.borrow_mut();
        while let Some(step) = plan(&mut *kept)? {
            kept.take(step);
        }
        Ok(())
    }
}

impl Kept {
    fn take(&mut self, step: Step) {
        self.now.today = step.today;
        if let Some(NewSeason { number, teams }) = step.new_season {
            let teams = teams.into_iter();
            self.teams
                .extend(teams.map(|(id, teams)| ((id, number), teams)));
        }
        let new = step.new_matches.into_iter();
        self.matches.extend(new.map(|due| (due, None)));
        for PlayedMatch { id, score, games } in step.results {
            let mut all = self.matches.iter_mut();
            let (_, kept) = all.find(|(due, _)| due.id == id).unwrap();
            assert_eq!(kept.replace(score), None, "{id} is played twice");
            self.games.push((id, games));
        }
        self.morale.extend(step.morale);
        for (player, trust) in step.trust {
            self.characters.get_mut(&player).unwrap().trust = trust;
        }
        for (number, ending) in step.endings {
            let mut all = self.talks.iter_mut();
            let kept = all.find(|kept| kept.number == number).unwrap();
            kept.ending = Some(ending);
        }
        if let Some(talk) = step.asked {
            self.talks.push(KeptTalk {
                number: u32::try_from(self.talks.len()).unwrap() + 1,
                talk,
                ending: None,
            });
        }
        assert_eq!((step.held, step.response), (None, None));
        assert_eq!(step.articles, []);
    }

    fn kept(&self, id: &TournamentId, season: u16) -> Option<KeptTournament> {
        let tournament = self.world.tournaments.get(id)?.clone();
        let region = tournament.region.as_ref();
        let weeks = Seasons::new(self.world.start.season()).weeks_to(season);
        Some(KeptTournament {
            region: region.and_then(|region| self.world.regions.get(region).cloned()),
            logo: self.world.tournament_logos.get(id).cloned(),
            tournament: Tournament {
                teams: self.teams[&(id.clone(), season)].clone(),
                ..tournament.moved(weeks)
            },
        })
    }

    fn players(&self) -> &moba::Content {
        let GenreContent::Moba(content) = &self.world.genre;
        content
    }
}

fn plays(game: &Match, team: &TeamId) -> bool {
    [&game.teams.0, &game.teams.1].contains(&team)
}

impl Save for Kept {
    fn now(&mut self) -> Result<Now, BrokenSave> {
        Ok(self.now.clone())
    }

    fn seasons(&mut self) -> Result<Seasons, BrokenSave> {
        Ok(Seasons::new(self.world.start.season()))
    }

    fn seed(&mut self) -> Result<u64, BrokenSave> {
        Ok(self.seed)
    }

    fn effects(&mut self) -> Result<BTreeSet<Effect>, BrokenSave> {
        Ok(BTreeSet::new())
    }

    fn team(&mut self, id: &TeamId) -> Result<(Team, Option<Svg>), BrokenSave> {
        Ok((
            self.world.teams[id].clone(),
            self.world.logos.get(id).cloned(),
        ))
    }

    fn players_of(&mut self, team: &TeamId) -> Result<GenreContent, BrokenSave> {
        let all = self.players();
        let players = all.players.iter();
        let own = players.filter(|(_, player)| player.team.as_ref() == Some(team));
        Ok(GenreContent::Moba(moba::Content {
            roles: all.roles.clone(),
            players: own
                .map(|(id, player)| (id.clone(), player.clone()))
                .collect(),
        }))
    }

    fn pictures_of(&mut self, _: &TeamId) -> Result<BTreeMap<PlayerId, Image>, BrokenSave> {
        Ok(BTreeMap::new())
    }

    fn morale(&mut self) -> Result<BTreeMap<PlayerId, Morale>, BrokenSave> {
        Ok(self.morale.clone())
    }

    fn trust(&mut self) -> Result<BTreeMap<PlayerId, Trust>, BrokenSave> {
        let all = self.characters.iter();
        Ok(all.map(|(id, one)| (id.clone(), one.trust)).collect())
    }

    fn personality(&mut self, player: &PlayerId) -> Result<Personality, BrokenSave> {
        Ok(self.characters[player].personality)
    }

    fn talks(&mut self) -> Result<Vec<KeptTalk>, BrokenSave> {
        Ok(self.talks.clone())
    }

    fn last_results(&mut self, team: &TeamId, most: u8) -> Result<Vec<(Match, Score)>, BrokenSave> {
        let all = self
            .matches
            .iter()
            .filter(|(due, _)| plays(&due.game, team));
        let mut over: Vec<(Match, Score)> = all
            .filter_map(|(due, score)| Some((due.game.clone(), (*score)?)))
            .collect();
        over.sort_by_key(|(game, _)| game.date);
        over.reverse();
        over.truncate(most.into());
        Ok(over)
    }

    fn games(&mut self, id: &MatchId) -> Result<GameRecords, BrokenSave> {
        let mut all = self.games.iter();
        let found = all.find(|(of, _)| of == id);
        Ok(found.map_or(GameRecords::Moba(Vec::new()), |(_, games)| games.clone()))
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
        let season = self.season()?;
        let ids = self.world.tournaments.keys();
        let all = ids.filter_map(|id| Some((id.clone(), self.kept(id, season)?)));
        Ok(all.collect())
    }

    fn tournament(&mut self, id: &TournamentId) -> Result<Option<KeptTournament>, BrokenSave> {
        let season = self.season()?;
        Ok(self.kept(id, season))
    }

    fn season_matches(
        &mut self,
        tournament: &TournamentId,
        split: &Key,
        season: u16,
    ) -> Result<Vec<KeptMatch>, BrokenSave> {
        let of = (tournament, split, season);
        let all = self.matches.iter();
        let own = all.filter(|(due, _)| (&due.id.tournament, &due.id.split, due.id.season) == of);
        let mut own: Vec<KeptMatch> = own
            .map(|(due, score)| KeptMatch {
                stage: due.id.stage.clone(),
                number: due.id.number,
                game: due.game.clone(),
                score: *score,
            })
            .collect();
        let split = self.world.tournaments[tournament].splits.get(split);
        let stages = split.unwrap().stages.all();
        own.sort_by_key(|one| {
            let place = stages.iter().position(|(key, _)| *key == one.stage);
            (place, one.number)
        });
        Ok(own)
    }

    fn due_on(&mut self, day: Date) -> Result<Vec<DueMatch>, BrokenSave> {
        let all = self.matches.iter();
        let due = all.filter(|(due, score)| due.game.date == day && score.is_none());
        Ok(due.map(|(due, _)| due.clone()).collect())
    }

    fn next_match_day(&mut self, team: &TeamId) -> Result<Option<Date>, BrokenSave> {
        let all = self.matches.iter();
        let own = all.filter(|(due, score)| score.is_none() && plays(&due.game, team));
        Ok(own.map(|(due, _)| due.game.date).min())
    }

    fn taunts(&mut self, _: Date) -> Result<Vec<KeptTaunt>, BrokenSave> {
        Ok(Vec::new())
    }

    /// Nobody writes anything, so the years go by faster.
    fn news_choices(&mut self) -> Result<NewsChoices, BrokenSave> {
        Ok(NewsChoices::default())
    }
}
