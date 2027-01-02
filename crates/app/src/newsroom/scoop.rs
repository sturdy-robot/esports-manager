// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Everything that the news knows about one match.

use std::collections::{BTreeMap, BTreeSet};

use domain::{
    AfterWin, BeforeMatch, Description, Gap, Mark, Match, Party, PlayerDay, PlayerId, PortalId,
    RegionId, RegionSide, Scoop, Score, Situation, TablePlace, TeamForm, TeamId,
};
use moba::{Figure, GameFact, GameRecord, Games, PlayerRecord, role_words};

use super::stage::StageToday;
use super::trash_talk::TrashTalk;
use super::{Value, Won, stars};
use crate::news_fact::NewsFact;
use crate::results::{DayResult, GameRecords};
use crate::taunts::finals_won;
use crate::{BrokenSave, DueMatch, GenreContent, Save};

/// A longer run is never counted, because nobody has one.
const LONGEST_RUN: u8 = u8::MAX;

/// A match, from the side of those who write about it.
pub(super) struct MatchScoop<'a> {
    situation: Situation,
    games: Games<'a>,
    /// Everyone who played. The best winner and the worst loser come first.
    players: Vec<PlayerId>,
    days: BTreeMap<PlayerId, PlayerDay>,
    /// What people notice about everyone who played.
    pub(super) natures: BTreeMap<PlayerId, Vec<Description>>,
    /// What everyone who played does in their team.
    roles: BTreeMap<PlayerId, Value>,
    /// What they said to each other before it.
    trash_talk: TrashTalk,
    /// What the table and the calendar say about both teams, by the gap's name.
    values: BTreeMap<&'static str, Value>,
    winner: (&'a TeamId, RegionId),
    loser: (&'a TeamId, RegionId),
    portals: BTreeMap<PortalId, Option<RegionId>>,
}

impl<'a> MatchScoop<'a> {
    pub(super) fn gather(
        save: &mut dyn Save,
        won: &Won<'a>,
        (today, new): (&[DayResult], &[DueMatch]),
        portals: &BTreeMap<PortalId, Option<RegionId>>,
    ) -> Result<Self, BrokenSave> {
        let GameRecords::Moba(records) = &won.result.games;
        let games = Games {
            records,
            has_first_won: !won.is_winner_second(),
        };
        let stars = stars::of(save, &won.due.id)?;
        let trash_talk = TrashTalk::read(save, (&won.due.id, won.due.game.date))?;
        let (players, days) = days(&games, &stars, &trash_talk);
        let earlier = won.earlier(today);
        let stage = StageToday::read(save, won, earlier, (today, new))?;
        let mut values = BTreeMap::new();
        if let Some(stage) = &stage {
            stage.tell("winner", won.winner, &mut values);
            stage.tell("loser", won.loser, &mut values);
        }
        let mut form = |team: &TeamId| {
            let places = stage.as_ref().map(|stage| stage.places(team));
            let results = last_results(save, team, earlier)?;
            let form = form_of(team, &results, places.unwrap_or_default());
            Ok::<_, BrokenSave>((form, results))
        };
        let (winner, mut between) = form(won.winner)?;
        let (loser, _) = form(won.loser)?;
        between.retain(|(game, _)| {
            let (first, second) = &game.teams;
            [first, second].contains(&won.loser)
        });
        let stakes = stage
            .as_ref()
            .map_or_default(|stage| stage.stakes(won.winner));
        let situation = Situation {
            chance: won.chance,
            best_of: won.due.game.best_of,
            lost_games: won.games.1,
            loser_led: loser_led(&games),
            winner,
            loser,
            winner_won_last: run(&between, won.winner, true),
            loser_won_last: run(&between, won.winner, false),
            finals_won: finals_before(save, won, stakes.winner)?,
            stakes,
        };
        let roles = [roles(save, won.winner)?, roles(save, won.loser)?];
        let natures = natures(save, &players)?;
        let mut region = |team: &TeamId| Ok::<_, BrokenSave>(save.team(team)?.0.region);
        Ok(Self {
            situation,
            games,
            natures,
            players,
            days,
            roles: roles.into_iter().flatten().collect(),
            trash_talk,
            values,
            winner: (won.winner, region(won.winner)?),
            loser: (won.loser, region(won.loser)?),
            portals: portals.clone(),
        })
    }

    pub(super) fn is_between_regions(&self) -> bool {
        self.winner.1 != self.loser.1
    }

    /// Which team a player was in.
    pub(super) fn party_of(&self, player: &PlayerId) -> Option<Party> {
        let day = self.days.get(player)?;
        Some(if day.has_won {
            Party::Winner
        } else {
            Party::Loser
        })
    }

    /// What someone had to do with trash talk before the match.
    pub(super) fn before_of(&self, player: &PlayerId) -> BeforeMatch {
        self.trash_talk.of(player)
    }

    /// How someone played.
    pub(super) fn mark_of(&self, player: &PlayerId) -> Option<Mark> {
        Some(self.days.get(player)?.mark)
    }

    /// How long the run of a fact is, if it is about one that can go on.
    pub(super) const fn run(&self, fact: NewsFact) -> Option<usize> {
        match fact {
            NewsFact::Team(fact) => self.situation.run(fact),
            NewsFact::Player(_) | NewsFact::Moba(_) | NewsFact::Taunt(_) => None,
        }
    }

    /// What a gap stands for in a text about these facts and this player. The
    /// article itself has the teams, the score and the tournament.
    pub(super) fn value(
        &self,
        gap: Gap,
        facts: &[NewsFact],
        player: Option<&PlayerId>,
    ) -> Option<Value> {
        if gap == Gap::STREAK {
            let streak = facts.iter().find_map(|fact| match fact {
                NewsFact::Team(fact) => self.situation.streak(*fact),
                NewsFact::Player(_) | NewsFact::Moba(_) | NewsFact::Taunt(_) => None,
            });
            return streak.map(|streak| Value::Number(number(streak)));
        }
        if gap == Gap::PLAYER {
            return player.cloned().map(Value::Player);
        }
        if gap == Gap::ROLE {
            return self.roles.get(player?).cloned();
        }
        if gap == Gap::PLAYER_TEAM {
            let team = match self.party_of(player?)? {
                Party::Winner => self.winner.0,
                Party::Loser => self.loser.0,
            };
            return Some(Value::Team(team.clone()));
        }
        if gap == Gap::TARGET {
            let target = self.trash_talk.other(player?)?;
            return Some(Value::Player(target.clone()));
        }
        if gap == Gap::TARGET_ROLE {
            return self.roles.get(self.trash_talk.other(player?)?).cloned();
        }
        if gap == Gap::SAID {
            return self.trash_talk.said(player?).cloned().map(Value::Said);
        }
        if let Some(value) = self.values.get(gap.as_str()) {
            return Some(value.clone());
        }
        let facts: Vec<GameFact> = facts
            .iter()
            .filter_map(|fact| match fact {
                NewsFact::Moba(fact) => Some(*fact),
                NewsFact::Team(_) | NewsFact::Player(_) | NewsFact::Taunt(_) => None,
            })
            .collect();
        Some(match self.games.tell(gap, &facts, player)? {
            Figure::Kda(kills, deaths, assists) => {
                Value::Text(format!("{kills}/{deaths}/{assists}"))
            }
            Figure::Number(number) => Value::Number(number),
        })
    }
}

/// The matches that a team played before this one, also today. The newest comes
/// first.
fn last_results(
    save: &mut dyn Save,
    team: &TeamId,
    earlier: &[DayResult],
) -> Result<Vec<(Match, Score)>, BrokenSave> {
    let today = earlier.iter().rev().map(|one| (&one.due.game, one.score));
    let own = today.filter(|(game, _)| [&game.teams.0, &game.teams.1].contains(&team));
    let mut all: Vec<_> = own.map(|(game, score)| (game.clone(), score)).collect();
    all.extend(save.last_results(team, LONGEST_RUN)?);
    Ok(all)
}

impl Scoop<NewsFact> for MatchScoop<'_> {
    fn players(&self) -> &[PlayerId] {
        &self.players
    }

    fn holds(&self, fact: &NewsFact, player: Option<&PlayerId>) -> bool {
        match fact {
            NewsFact::Team(fact) => self.situation.has(*fact),
            NewsFact::Player(fact) => player
                .and_then(|player| self.days.get(player))
                .is_some_and(|day| day.has(*fact)),
            NewsFact::Moba(fact) => self.games.has(*fact, player),
            // The match is over.
            NewsFact::Taunt(_) => false,
        }
    }

    fn knows(&self, gap: Gap, facts: &[NewsFact], player: Option<&PlayerId>) -> bool {
        is_in_article(gap) || self.value(gap, facts, player).is_some()
    }

    fn side(&self, portal: &PortalId) -> Option<RegionSide> {
        let region = self.portals.get(portal)?.as_ref()?;
        if !self.is_between_regions() {
            return None;
        }
        if *region == self.winner.1 {
            Some(RegionSide::Won)
        } else {
            (*region == self.loser.1).then_some(RegionSide::Lost)
        }
    }
}

/// What people notice about each of these.
fn natures(
    save: &mut dyn Save,
    players: &[PlayerId],
) -> Result<BTreeMap<PlayerId, Vec<Description>>, BrokenSave> {
    let natures = players.iter().map(|player| {
        let personality = save.personality(player)?;
        Ok((player.clone(), personality.descriptions()))
    });
    natures.collect()
}

/// The role of each player of a team, or its name if no text has words for it.
pub(super) fn roles(
    save: &mut dyn Save,
    team: &TeamId,
) -> Result<Vec<(PlayerId, Value)>, BrokenSave> {
    let GenreContent::Moba(squad) = save.players_of(team)?;
    let role = |(id, player): (&PlayerId, &moba::Player)| {
        let value = if role_words(&player.role, "en").is_some() {
            Value::Role(player.role.clone())
        } else {
            Value::Text(squad.roles.get(&player.role)?.name.to_string())
        };
        Some((id.clone(), value))
    };
    Ok(squad.players.iter().filter_map(role).collect())
}

/// How a team was doing before the match, and its places before and after it.
fn form_of(
    team: &TeamId,
    results: &[(Match, Score)],
    (before, now): (Option<TablePlace>, Option<TablePlace>),
) -> TeamForm {
    TeamForm {
        won: run(results, team, true),
        lost: run(results, team, false),
        before,
        now,
    }
}

/// How many finals in a row the winner had won against the loser. Any other match
/// has none.
fn finals_before(save: &mut dyn Save, won: &Won<'_>, after: AfterWin) -> Result<usize, BrokenSave> {
    if after == AfterWin::Title {
        finals_won(save, (won.winner, won.loser))
    } else {
        Ok(0)
    }
}

/// How many matches in a row a team has won, or lost. The newest comes first.
fn run(results: &[(Match, Score)], team: &TeamId, has_won: bool) -> usize {
    let in_a_row = results.iter().take_while(|(game, score)| {
        let (first, second) = score.games();
        let is_first = game.teams.0 == *team;
        (first.cmp(&second).is_gt() == is_first) == has_won
    });
    in_a_row.count()
}

/// By how many games the loser was ahead at most.
fn loser_led(games: &Games<'_>) -> u8 {
    let mut ahead = 0_i8;
    let after_each = games.records.iter().map(|game: &GameRecord| {
        ahead += if game.has_first_won == games.has_first_won {
            -1
        } else {
            1
        };
        ahead
    });
    let most = after_each.max().unwrap_or(0);
    u8::try_from(most).unwrap_or(0)
}

/// How the match went for everyone who played, and the order in which an article
/// would rather talk about them.
fn days(
    games: &Games<'_>,
    stars: &BTreeSet<PlayerId>,
    trash_talk: &TrashTalk,
) -> (Vec<PlayerId>, BTreeMap<PlayerId, PlayerDay>) {
    let all = games.players();
    let of = |has_won| {
        let own = all.iter().filter(move |(_, won)| *won == has_won);
        own.map(|(sum, _)| sum.clone()).collect::<Vec<_>>()
    };
    let (winners, losers) = (of(true), of(false));
    let best = PlayerRecord::best(&winners);
    let worst = PlayerRecord::worst(&losers);
    let first = [best, worst].into_iter().flatten().map(|one| &one.player);
    let mut order: Vec<PlayerId> = first.cloned().collect();
    let others = all.iter().map(|(sum, _)| &sum.player);
    let others: Vec<PlayerId> = others.filter(|one| !order.contains(one)).cloned().collect();
    let extremes = order.clone();
    order.extend(others);
    let day = |(sum, has_won): &(PlayerRecord, bool)| {
        let day = PlayerDay {
            mark: sum.mark,
            has_won: *has_won,
            is_extreme: extremes.contains(&sum.player),
            is_star: stars.contains(&sum.player),
            before: trash_talk.of(&sum.player),
        };
        (sum.player.clone(), day)
    };
    let days = all.iter().map(day).collect();
    (order, days)
}

/// Whether the article itself has what this gap stands for.
pub(super) fn is_in_article(gap: Gap) -> bool {
    Gap::IN_ARTICLE.contains(&gap)
}

pub(super) fn number(of: usize) -> u32 {
    u32::try_from(of).unwrap_or(u32::MAX)
}
