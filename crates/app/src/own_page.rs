// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Where the user's own team plays.

use domain::Date;

use crate::draw::is_in;
use crate::tournament_page::page_before;
use crate::{BrokenSave, KeptMatch, Now, Save, TournamentPage};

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

/// The page with the first of these matches of the user's team, which can be in an
/// event. Without one, it is the page of the league.
pub(crate) fn match_page(
    save: &mut impl Save,
    is_wanted: impl Fn(&KeptMatch) -> bool,
    hidden_from: Option<Date>,
) -> Result<Option<TournamentPage>, BrokenSave> {
    let Now { team, .. } = save.now()?;
    let mut all = Vec::new();
    for (id, kept) in save.tournaments()? {
        for (split, _) in kept.tournament.splits.iter() {
            let matches = save.matches(&id, split)?.into_iter();
            let own = matches.filter(|one| is_in(&one.game, &team) && is_wanted(one));
            let first = own.map(|one| one.game.date).min();
            all.extend(first.map(|day| (day, id.clone(), split.to_string())));
        }
    }
    match all.into_iter().min() {
        Some((_, id, split)) => page_before(save, &id, Some(&split), hidden_from),
        None => own_page(save, hidden_from),
    }
}
