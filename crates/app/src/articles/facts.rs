// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What the gaps of an article stand for.

use std::collections::BTreeMap;

use domain::{Gap, Locale, Pronouns, TeamId, WordGender, WordGenders};

use moba::{RoleId, role_words};

use super::{ArticlePlayer, ArticleResult, ArticleSide, NO_COLOUR, NewsArchive, Word};
use crate::{AboutMatch, BrokenSave, TeamSummary, TournamentSummary, Value};

/// What a gap stands for, in every language.
pub(super) enum Filled {
    Team(TeamSummary, WordGenders),
    Tournament(TournamentSummary, WordGenders),
    Player(ArticlePlayer, Pronouns),
    Role(RoleId, Pronouns),
    Number(u32),
    Place(u32),
    Text(String),
}

impl Filled {
    pub(super) fn word(&self, language: &Locale) -> Word {
        match self {
            Self::Team(team, _) => Word::Team(team.clone()),
            Self::Tournament(tournament, _) => Word::Tournament(tournament.clone()),
            Self::Player(player, _) => Word::Player(player.clone()),
            Self::Role(role, pronouns) => {
                let words = role_words(role, language.language());
                let [first, feminine] = words.unwrap_or_default();
                let is_feminine = *pronouns == Pronouns::She;
                Word::Text(if is_feminine { feminine } else { first }.to_owned())
            }
            Self::Number(number) => Word::Text(grouped(*number, language)),
            Self::Place(place) => Word::Text(ordinal(*place, language)),
            Self::Text(text) => Word::Text(text.clone()),
        }
    }

    /// The gender that the words around it follow. Nobody has to say it, and then
    /// it is the first one.
    pub(super) fn gender(&self, language: &Locale) -> WordGender {
        match self {
            Self::Team(_, genders) | Self::Tournament(_, genders) => genders.in_language(language),
            Self::Player(_, Pronouns::She) | Self::Role(_, Pronouns::She) => WordGender::Feminine,
            Self::Player(_, Pronouns::He | Pronouns::They)
            | Self::Role(_, Pronouns::He | Pronouns::They)
            | Self::Number(_)
            | Self::Place(_)
            | Self::Text(_) => WordGender::default(),
        }
    }
}

/// What is the same in all of an article.
pub(super) struct Facts {
    teams: [(TeamSummary, WordGenders); 2],
    filled: BTreeMap<&'static str, Filled>,
    pub(super) colours: [String; 2],
    games: (u8, u8),
    pub(super) is_winner_second: bool,
}

impl Facts {
    pub(super) fn read(
        save: &mut impl NewsArchive,
        about: &AboutMatch,
    ) -> Result<Self, BrokenSave> {
        let AboutMatch {
            tournament: id,
            winner,
            loser,
            games,
            is_winner_second,
        } = about;
        let (winner, first) = team(save, winner)?;
        let (loser, second) = team(save, loser)?;
        let (won, lost) = games;
        let score = Filled::Text(format!("{won}\u{2013}{lost}"));
        let mut filled = BTreeMap::from([(Gap::SCORE.as_str(), score)]);
        if let Some(kept) = save.tournament(id)? {
            let summary = TournamentSummary::new(id, &kept.tournament, kept.logo);
            let league = Filled::Tournament(summary, kept.tournament.genders);
            filled.insert(Gap::LEAGUE.as_str(), league);
        }
        for (gap, (summary, genders)) in [(Gap::WINNER, &winner), (Gap::LOSER, &loser)] {
            let team = Filled::Team(summary.clone(), genders.clone());
            filled.insert(gap.as_str(), team);
        }
        Ok(Self {
            teams: [winner, loser],
            filled,
            colours: [first, second],
            games: *games,
            is_winner_second: *is_winner_second,
        })
    }

    pub(super) fn get(&self, gap: Gap) -> Option<&Filled> {
        self.filled.get(gap.as_str())
    }

    pub(super) fn result(&self) -> ArticleResult {
        let side = |(team, _): &(TeamSummary, WordGenders), won| ArticleSide {
            team: team.clone(),
            won,
        };
        let [winner, loser] = &self.teams;
        let (winner, loser) = (side(winner, self.games.0), side(loser, self.games.1));
        let (first, second) = if self.is_winner_second {
            (loser, winner)
        } else {
            (winner, loser)
        };
        ArticleResult { first, second }
    }
}

/// A team with the gender of its name and its colour in a drawing.
fn team(
    save: &mut impl NewsArchive,
    id: &TeamId,
) -> Result<((TeamSummary, WordGenders), String), BrokenSave> {
    let (team, logo) = save.team(id)?;
    let colour = team.colour.as_ref();
    let colour = colour
        .map_or(NO_COLOUR, |colour| colour.as_str())
        .to_owned();
    let summary = TeamSummary::new(id, &team, logo.as_ref());
    Ok(((summary, team.genders), colour))
}

/// What the gaps of one excerpt stand for, besides what the article knows.
pub(super) fn values(
    save: &mut impl NewsArchive,
    values: &BTreeMap<String, Value>,
) -> Result<BTreeMap<String, Filled>, BrokenSave> {
    let mut fill = |gap: &str, value: &Value| {
        Ok(match value {
            Value::Team(id) => {
                let ((summary, genders), _) = team(save, id)?;
                Filled::Team(summary, genders)
            }
            Value::Player(id) => {
                let person = save.player(id)?;
                let player = ArticlePlayer {
                    id: id.to_string(),
                    nickname: person.nickname.to_string(),
                };
                Filled::Player(player, person.pronouns)
            }
            Value::Role(role) => {
                let of = if gap == Gap::SPEAKER_ROLE.as_str() {
                    Gap::SPEAKER
                } else {
                    Gap::PLAYER
                };
                let pronouns = match values.get(of.as_str()) {
                    Some(Value::Player(id)) => save.player(id)?.pronouns,
                    _ => Pronouns::default(),
                };
                Filled::Role(role.clone(), pronouns)
            }
            Value::Number(number) => Filled::Number(*number),
            Value::Place(place) => Filled::Place(*place),
            Value::Text(text) => Filled::Text(text.clone()),
        })
    };
    let filled = values
        .iter()
        .map(|(gap, value)| Ok((gap.clone(), fill(gap, value)?)));
    filled.collect()
}

/// A number with its thousands apart, where the game knows how a language does it.
fn grouped(number: u32, language: &Locale) -> String {
    let mark = match language.language() {
        "en" => ',',
        "pt" => '.',
        _ => return number.to_string(),
    };
    let digits = number.to_string();
    let with_marks = digits.char_indices().flat_map(|(place, digit)| {
        let is_apart = place > 0 && (digits.len() - place).is_multiple_of(3);
        is_apart.then_some(mark).into_iter().chain([digit])
    });
    with_marks.collect()
}

/// A place in a table, such as `3rd`. A language that the game doesn't know gets
/// the number alone.
fn ordinal(place: u32, language: &Locale) -> String {
    match language.language() {
        "en" => {
            let ending = match (place % 100, place % 10) {
                (11..=13, _) => "th",
                (_, 1) => "st",
                (_, 2) => "nd",
                (_, 3) => "rd",
                _ => "th",
            };
            format!("{place}{ending}")
        }
        // The word after it is "lugar".
        "pt" => format!("{place}º"),
        _ => place.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use domain::Locale;

    use super::{grouped, ordinal};

    fn locale(code: &str) -> Locale {
        Locale::new(code).unwrap()
    }

    // spec: NEWS-024
    #[test]
    fn a_big_number_is_easy_to_read() {
        let in_english = |number| grouped(number, &locale("en"));
        let all = [0, 999, 1000, 6200, 12_045, 1_000_000].map(in_english);
        let expected = ["0", "999", "1,000", "6,200", "12,045", "1,000,000"];
        assert_eq!(all, expected);
        assert_eq!(grouped(6200, &locale("pt-BR")), "6.200");
        assert_eq!(grouped(6200, &locale("ko")), "6200");
    }

    // spec: NEWS-024
    #[test]
    fn a_place_is_written_as_in_the_language() {
        let in_english = |place| ordinal(place, &locale("en"));
        let all = [1, 2, 3, 4, 11, 12, 13, 21, 22, 23, 111].map(in_english);
        let expected = [
            "1st", "2nd", "3rd", "4th", "11th", "12th", "13th", "21st", "22nd", "23rd", "111th",
        ];
        assert_eq!(all, expected);
        assert_eq!(ordinal(3, &locale("pt-BR")), "3º");
        assert_eq!(ordinal(3, &locale("ko")), "3");
    }
}
