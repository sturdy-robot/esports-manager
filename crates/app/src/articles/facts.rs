// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use domain::{Fill, Forms, Locale, WordGenders};

use super::{ArticleResult, ArticleSide, NO_COLOUR, NewsArchive, Word};
use crate::{AboutMatch, BrokenSave, TeamSummary, TournamentSummary};

/// Something with a name, and the gender of that name.
struct Named<T> {
    summary: T,
    genders: WordGenders,
}

/// The names that fill a story.
pub(super) struct Facts {
    winner: Named<TeamSummary>,
    loser: Named<TeamSummary>,
    tournament: Option<Named<TournamentSummary>>,
    pub(super) colours: [String; 2],
    games: (u8, u8),
    pub(super) is_winner_second: bool,
    streak: Option<u32>,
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
            streak,
        } = about;
        let mut colours = [NO_COLOUR; 2].map(str::to_owned);
        let mut team = |id, place: usize| {
            let (team, logo) = save.team(id)?;
            if let (Some(colour), Some(own)) = (colours.get_mut(place), &team.colour) {
                own.as_str().clone_into(colour);
            }
            Ok(Named {
                summary: TeamSummary::new(id, &team, logo.as_ref()),
                genders: team.genders,
            })
        };
        let (winner, loser) = (team(winner, 0)?, team(loser, 1)?);
        let tournament = save.tournament(id)?.map(|kept| Named {
            summary: TournamentSummary::new(id, &kept.tournament, kept.logo),
            genders: kept.tournament.genders,
        });
        Ok(Self {
            winner,
            loser,
            tournament,
            colours,
            games: *games,
            is_winner_second: *is_winner_second,
            streak: *streak,
        })
    }

    pub(super) fn result(&self) -> ArticleResult {
        let side = |team: &Named<TeamSummary>, won| ArticleSide {
            team: team.summary.clone(),
            won,
        };
        let winner = side(&self.winner, self.games.0);
        let loser = side(&self.loser, self.games.1);
        let (first, second) = if self.is_winner_second {
            (loser, winner)
        } else {
            (winner, loser)
        };
        ArticleResult { first, second }
    }

    pub(super) fn word(&self, fill: Fill) -> Option<Word> {
        let (won, lost) = self.games;
        Some(match fill {
            Fill::Winner => Word::Team(self.winner.summary.clone()),
            Fill::Loser => Word::Team(self.loser.summary.clone()),
            Fill::League => Word::Tournament(self.tournament.as_ref()?.summary.clone()),
            Fill::Score => Word::Text(format!("{won}\u{2013}{lost}")),
            Fill::Streak => Word::Text(self.streak?.to_string()),
        })
    }

    /// The form of a word that goes with this name.
    pub(super) fn form(&self, forms: &Forms, of: Fill, language: &Locale) -> Option<Word> {
        let genders = match of {
            Fill::Winner => &self.winner.genders,
            Fill::Loser => &self.loser.genders,
            Fill::League => &self.tournament.as_ref()?.genders,
            Fill::Score | Fill::Streak => return None,
        };
        let form = forms.of(genders.in_language(language));
        Some(Word::Text(form.to_owned()))
    }
}
