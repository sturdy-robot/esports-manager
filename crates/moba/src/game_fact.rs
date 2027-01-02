// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What can be true about the games of a match, for those who write about it.

use domain::{Count, Fact, Form, Gap, Listed, Mark, Party, PlayerId, Theme, is_same_kind};

use crate::{GameRecord, Lead, PlayerRecord, TeamRecord};

/// A match in which a team got worse has at least this many games of it.
const TILT: usize = 3;

/// Something that a storyline needs to be true about the games of a match, or
/// about how a player did in them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum GameFact {
    /// The player killed all five opponents in a row.
    Pentakill,
    /// The player killed four of them in a row.
    QuadraKill,
    /// The player died in no game.
    NeverDied,
    /// The player died this many times in one game.
    DiedOften(Count),
    /// The winner was behind by this much gold in the last game.
    Comeback(u32),
    /// A decision of the losing team turned a game that it was winning.
    BadCall,
    /// The losing team got worse from game to game after it had won one.
    Tilt,
    /// A game ended before this minute.
    Quick(Count),
    /// A game went on after this minute.
    Long(Count),
    /// A game had more than one kill a minute.
    Bloody,
    /// A game had fewer than one kill every three minutes.
    Quiet,
    /// A game was the shortest, longest or bloodiest of the league's season.
    LeagueRecord,
}

/// The games of a match that someone won.
#[derive(Debug, Clone, Copy)]
pub struct Games<'a> {
    /// What happened in each one, in order.
    pub records: &'a [GameRecord],
    /// Whether the team that the match lists first won the match.
    pub has_first_won: bool,
}

/// What a text can name about the games or about a player in them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Figure {
    /// Kills, deaths and assists, in this order.
    Kda(u32, u32, u32),
    /// Something to count.
    Number(u32),
}

impl GameFact {
    /// What a text about a player can name, whatever the fact is.
    pub const OF_PLAYER: [Gap; 5] = [
        Gap::ROLE,
        Gap::plain("kda"),
        Gap::plain("kills"),
        Gap::plain("deaths"),
        Gap::plain("assists"),
    ];

    const fn is_about_player(self) -> bool {
        matches!(
            self,
            Self::Pentakill | Self::QuadraKill | Self::NeverDied | Self::DiedOften(_)
        )
    }
}

impl<'a> Games<'a> {
    /// Whether this is true, about this player if the fact is about one.
    #[must_use]
    pub fn has(&self, fact: GameFact, player: Option<&PlayerId>) -> bool {
        let sum = || self.sum(player?);
        let has_kills = |kills| sum().is_some_and(|sum| sum.multi_kill == Some(kills));
        match fact {
            GameFact::Pentakill => has_kills(5),
            GameFact::QuadraKill => has_kills(4),
            GameFact::NeverDied => sum().is_some_and(|sum| sum.deaths == 0),
            GameFact::DiedOften(least) => player
                .and_then(|player| self.most_deaths(player))
                .is_some_and(|deaths| deaths >= number(least)),
            GameFact::Comeback(gold) => self.comeback().is_some_and(|lead| lead.gold >= gold),
            GameFact::BadCall => self.bad_call().is_some(),
            GameFact::Tilt => self.has_tilt(),
            // The game keeps no records of a league yet.
            GameFact::LeagueRecord => false,
            GameFact::Quick(_) | GameFact::Long(_) | GameFact::Bloody | GameFact::Quiet => {
                self.game(fact).is_some()
            }
        }
    }

    /// What a gap stands for in a text about this fact and this player.
    #[must_use]
    pub fn tell(&self, gap: Gap, facts: &[GameFact], player: Option<&PlayerId>) -> Option<Figure> {
        let of_player = || self.sum(player?);
        let of_game = |tell: fn(&GameRecord) -> u32| {
            let game = facts.iter().find_map(|fact| self.game(*fact))?;
            Some(Figure::Number(tell(game)))
        };
        // The gold and the minute of a comeback, or else of a bad call.
        let turn = || {
            let is_comeback = |fact: &GameFact| matches!(fact, GameFact::Comeback(_));
            if facts.iter().any(is_comeback) {
                return self.comeback().map(|Lead { gold, minute }| (gold, minute));
            }
            self.bad_call().map(|call| (call.gold, call.minute))
        };
        match gap.as_str() {
            "kda" => of_player().map(|sum| Figure::Kda(sum.kills, sum.deaths, sum.assists)),
            "kills" => of_player().map(|sum| Figure::Number(sum.kills)),
            "assists" => of_player().map(|sum| Figure::Number(sum.assists)),
            "deaths" => self.most_deaths(player?).map(Figure::Number),
            "gold" => turn().map(|(gold, _)| Figure::Number(gold)),
            "minute" => turn().map(|(_, minute)| Figure::Number(minute)),
            "minutes" => of_game(|game| game.minutes),
            "total_kills" => of_game(GameRecord::kills),
            _ => None,
        }
    }

    /// Everyone who played, and whether their team won.
    #[must_use]
    pub fn players(&self) -> Vec<(PlayerRecord, bool)> {
        let of = |has_won| {
            let sums = PlayerRecord::of_match(self.team(has_won));
            sums.into_iter().map(move |sum| (sum, has_won))
        };
        of(true).chain(of(false)).collect()
    }

    /// What the winner did in each game, or the loser.
    fn team(&self, has_won: bool) -> impl Iterator<Item = &'a TeamRecord> {
        let is_first = has_won == self.has_first_won;
        let records = self.records.iter();
        records.map(move |game| {
            let (first, second) = &game.teams;
            if is_first { first } else { second }
        })
    }

    fn sum(&self, player: &PlayerId) -> Option<PlayerRecord> {
        let mut players = self.players().into_iter().map(|(sum, _)| sum);
        players.find(|sum| sum.player == *player)
    }

    /// The most deaths of a player in one game.
    fn most_deaths(&self, player: &PlayerId) -> Option<u32> {
        let teams = self.team(true).chain(self.team(false));
        let own = teams.flat_map(|team| &team.players);
        let own = own.filter(|one| one.player == *player);
        own.map(|one| one.deaths).max()
    }

    /// The biggest lead of the losing team in the last game.
    fn comeback(&self) -> Option<Lead> {
        self.team(false).last()?.lead
    }

    /// The last bad call of the losing team, in a game that it lost.
    fn bad_call(&self) -> Option<crate::BadCall> {
        let lost = self.records.iter().rev();
        lost.filter(|game| game.has_first_won == self.has_first_won)
            .find_map(|game| game.bad_call)
    }

    /// Whether the losing team started with a win and led, and then most of its
    /// players did worse in each game.
    fn has_tilt(&self) -> bool {
        let is_won = |game: &GameRecord| game.has_first_won != self.has_first_won;
        let Some(from) = self.records.iter().rposition(is_won) else {
            return false;
        };
        let until = self.records.iter().take(from + 1);
        let has_led = until.filter(|game| is_won(game)).count() * 2 > from + 1;
        if !has_led || !self.records.first().is_some_and(is_won) {
            return false;
        }
        let games: Vec<&TeamRecord> = self.team(false).skip(from).collect();
        let Some((first, _)) = games.split_first().filter(|_| games.len() >= TILT) else {
            return false;
        };
        let falls = |player: &PlayerId| {
            let mark = |team: &&TeamRecord| {
                let mut players = team.players.iter();
                players
                    .find(|one| one.player == *player)
                    .map(|one| one.mark)
            };
            let marks: Option<Vec<Mark>> = games.iter().map(mark).collect();
            marks.is_some_and(|marks| marks.is_sorted_by(|one, next| one > next))
        };
        let fell = first.players.iter().filter(|one| falls(&one.player));
        fell.count() * 2 > first.players.len()
    }

    /// The game that a fact about a game is about. Of several, it is the one that
    /// shows it best.
    fn game(&self, fact: GameFact) -> Option<&'a GameRecord> {
        let all = self.records.iter();
        match fact {
            GameFact::Quick(before) => all
                .filter(|game| game.minutes < number(before))
                .min_by_key(|game| game.minutes),
            GameFact::Long(after) => all
                .filter(|game| game.minutes > number(after))
                .max_by_key(|game| game.minutes),
            GameFact::Bloody => all
                .filter(|game| game.kills() > game.minutes)
                .max_by_key(|game| game.kills()),
            GameFact::Quiet => all
                .filter(|game| game.kills() * 3 < game.minutes)
                .min_by_key(|game| game.kills()),
            GameFact::Pentakill
            | GameFact::QuadraKill
            | GameFact::NeverDied
            | GameFact::DiedOften(_)
            | GameFact::Comeback(_)
            | GameFact::BadCall
            | GameFact::Tilt
            | GameFact::LeagueRecord => None,
        }
    }
}

fn number(count: Count) -> u32 {
    u32::try_from(count.get()).unwrap_or(u32::MAX)
}

impl Fact for GameFact {
    fn is_like(&self, other: &Self) -> bool {
        is_same_kind(self, other)
    }

    fn excludes(&self, other: &Self) -> bool {
        matches!(
            (self, other),
            (Self::Pentakill, Self::QuadraKill) | (Self::NeverDied, Self::DiedOften(_))
        )
    }

    fn theme(&self) -> Theme {
        if self.is_about_player() {
            Theme::Player
        } else {
            Theme::Match
        }
    }

    fn party(&self) -> Party {
        if matches!(self, Self::BadCall | Self::Tilt) {
            Party::Loser
        } else {
            Party::Winner
        }
    }

    fn gaps(&self) -> &'static [Gap] {
        const TURN: &[Gap] = &[Gap::plain("gold"), Gap::plain("minute")];
        const GAME: &[Gap] = &[Gap::plain("minutes"), Gap::plain("total_kills")];
        match self {
            Self::Pentakill | Self::QuadraKill | Self::NeverDied | Self::DiedOften(_) => {
                &[Gap::PLAYER, Gap::PLAYER_TEAM]
            }
            Self::Comeback(_) | Self::BadCall => TURN,
            Self::Quick(_) | Self::Long(_) | Self::Bloody | Self::Quiet => GAME,
            Self::Tilt | Self::LeagueRecord => &[],
        }
    }
}

impl Listed for GameFact {
    const ALL: &'static [(&'static str, Form<Self>)] = &[
        ("Pentakill", Form::Plain(Self::Pentakill)),
        ("QuadraKill", Form::Plain(Self::QuadraKill)),
        ("NeverDied", Form::Plain(Self::NeverDied)),
        ("DiedOften", Form::Count(Self::DiedOften)),
        ("Comeback", Form::Amount(Self::Comeback)),
        ("BadCall", Form::Plain(Self::BadCall)),
        ("Tilt", Form::Plain(Self::Tilt)),
        ("Quick", Form::Count(Self::Quick)),
        ("Long", Form::Count(Self::Long)),
        ("Bloody", Form::Plain(Self::Bloody)),
        ("Quiet", Form::Plain(Self::Quiet)),
        ("LeagueRecord", Form::Plain(Self::LeagueRecord)),
    ];

    fn number(&self) -> Option<u32> {
        if let Self::DiedOften(count) | Self::Quick(count) | Self::Long(count) = self {
            Some(number(*count))
        } else if let Self::Comeback(gold) = self {
            Some(*gold)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests;
