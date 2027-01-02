// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What the gaps of an article stand for.

use std::collections::BTreeMap;

use domain::{
    Gap, Keyed, Locale, Person, PlayerId, Pronouns, ShortQuote, TeamId, TournamentId, Weekday,
    WordGender, WordGenders,
};

use moba::{RoleId, role_words};

use super::weekday::weekday;
use super::{
    ArticleFace, ArticlePlayer, ArticleResult, ArticleRivals, ArticleSide, NO_COLOUR, NewsArchive,
    Word,
};
use crate::{AboutMatch, AboutTaunt, BrokenSave, TeamSummary, TournamentSummary, Value};

/// What a gap stands for, in every language.
pub(super) enum Filled {
    Team(TeamSummary, WordGenders),
    Tournament(TournamentSummary, WordGenders),
    Player(ArticlePlayer, Pronouns),
    Role(RoleId, Pronouns),
    Number(u32),
    Place(u32),
    Weekday(Weekday),
    Said(Keyed<ShortQuote, Locale>),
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
            Self::Weekday(day) => Word::Text(weekday(*day, language).0.to_owned()),
            Self::Said(short) => {
                // Someone's own words are better than none.
                let words = short.get(language).or_else(|| Some(short.iter().next()?.1));
                Word::Text(words.map_or_else(String::new, |words| format!("“{words}”")))
            }
            Self::Text(text) => Word::Text(text.clone()),
        }
    }

    /// The gender that the words around it follow. Nobody has to say it, and then
    /// it is the first one.
    pub(super) fn gender(&self, language: &Locale) -> WordGender {
        match self {
            Self::Team(_, genders) | Self::Tournament(_, genders) => genders.in_language(language),
            Self::Player(_, Pronouns::She) | Self::Role(_, Pronouns::She) => WordGender::Feminine,
            Self::Weekday(day) => weekday(*day, language).1,
            Self::Player(_, Pronouns::He | Pronouns::They)
            | Self::Role(_, Pronouns::He | Pronouns::They)
            | Self::Number(_)
            | Self::Place(_)
            | Self::Said(_)
            | Self::Text(_) => WordGender::default(),
        }
    }
}

/// What is the same in all of an article.
pub(super) struct Facts {
    filled: BTreeMap<&'static str, Filled>,
    pub(super) colours: [String; 2],
    /// Whether the drawing has to show the two teams the other way round.
    pub(super) is_mirrored: bool,
    pub(super) shown: Shown,
}

/// What an article shows about its match.
pub(super) enum Shown {
    /// How it ended.
    Result(ArticleResult),
    /// Two of its players, who haven't played it yet.
    Rivals(ArticleRivals),
}

impl Facts {
    pub(super) fn of_match(
        save: &mut impl NewsArchive,
        about: &AboutMatch,
    ) -> Result<Self, BrokenSave> {
        let AboutMatch {
            tournament,
            winner,
            loser,
            games: (won, lost),
            is_winner_second,
        } = about;
        let (winner, first) = team(save, winner)?;
        let (loser, second) = team(save, loser)?;
        let side = |(team, _): &(TeamSummary, WordGenders), won: u8| ArticleSide {
            team: team.clone(),
            won,
        };
        let sides = (side(&winner, *won), side(&loser, *lost));
        let (first_side, second_side) = in_order(sides, *is_winner_second);
        let score = Filled::Text(format!("{won}\u{2013}{lost}"));
        let mut filled = BTreeMap::from([(Gap::SCORE.as_str(), score)]);
        filled.extend(league(save, tournament)?);
        for (gap, (summary, genders)) in [(Gap::WINNER, winner), (Gap::LOSER, loser)] {
            filled.insert(gap.as_str(), Filled::Team(summary, genders));
        }
        Ok(Self {
            filled,
            colours: [first, second],
            is_mirrored: *is_winner_second,
            shown: Shown::Result(ArticleResult {
                first: first_side,
                second: second_side,
            }),
        })
    }

    pub(super) fn of_taunt(
        save: &mut impl NewsArchive,
        about: &AboutTaunt,
    ) -> Result<Self, BrokenSave> {
        let mut face = |(player, of): &(PlayerId, TeamId)| {
            let ((team, _), colour) = team(save, of)?;
            let player = article_player(player, &save.player(player)?);
            Ok::<_, BrokenSave>((ArticleFace { player, team }, colour))
        };
        let faces = (face(&about.talker)?, face(&about.rival)?);
        let (first, second) = in_order(faces, about.is_talker_second);
        Ok(Self {
            filled: league(save, &about.of_match.tournament)?
                .into_iter()
                .collect(),
            colours: [first.1, second.1],
            is_mirrored: false,
            shown: Shown::Rivals(ArticleRivals {
                first: first.0,
                second: second.0,
            }),
        })
    }

    pub(super) fn get(&self, gap: Gap) -> Option<&Filled> {
        self.filled.get(gap.as_str())
    }
}

/// The two sides in the order of their match.
fn in_order<T>((one, other): (T, T), is_second: bool) -> (T, T) {
    if is_second {
        (other, one)
    } else {
        (one, other)
    }
}

/// The tournament, if the save has it.
fn league(
    save: &mut impl NewsArchive,
    id: &TournamentId,
) -> Result<Option<(&'static str, Filled)>, BrokenSave> {
    let kept = save.tournament(id)?;
    Ok(kept.map(|kept| {
        let summary = TournamentSummary::new(id, &kept.tournament, kept.logo);
        let league = Filled::Tournament(summary, kept.tournament.genders);
        (Gap::LEAGUE.as_str(), league)
    }))
}

pub(super) fn article_player(id: &PlayerId, person: &Person) -> ArticlePlayer {
    ArticlePlayer {
        id: id.to_string(),
        nickname: person.nickname.to_string(),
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
                Filled::Player(article_player(id, &person), person.pronouns)
            }
            Value::Role(role) => {
                let of = gap.strip_suffix("_role").unwrap_or(Gap::PLAYER.as_str());
                let pronouns = match values.get(of) {
                    Some(Value::Player(id)) => save.player(id)?.pronouns,
                    _ => Pronouns::default(),
                };
                Filled::Role(role.clone(), pronouns)
            }
            Value::Number(number) => Filled::Number(*number),
            Value::Place(place) => Filled::Place(*place),
            Value::Weekday(day) => Filled::Weekday(*day),
            Value::Said(quote) => Filled::Said(save.short_quote(quote)?),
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
