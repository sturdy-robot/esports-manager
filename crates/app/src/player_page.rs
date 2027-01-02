// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Everything that the user can know about one player.

mod matches;
mod skills;
#[cfg(test)]
mod tests;

use std::cmp::Reverse;

use domain::{Person, PlayerId, TeamId, Trust};
use moba::Member;
use serde::Serialize;
use specta::Type;

use crate::career::KnownTeams;
use crate::feelings::morale_of;
use crate::image::addresses;
use crate::inbox::known_about;
use crate::{
    BrokenSave, Description, GenreContent, HiddenOvr, Inbox, LanguageLevel, MoraleStep, Now,
    Pictures, PlayerForm, RoleSummary, Save, TeamSummary, TrustStep, inbox,
};

pub use matches::{MatchTotals, PlayerMatch};
pub use skills::{Importance, Rating, SkillLine, SkillName};

/// One player, as the user knows them today.
#[derive(Debug, PartialEq, Eq, Serialize, Type)]
pub struct PlayerPage {
    /// Their id, such as `player:pavio`.
    pub id: String,
    /// The name everyone knows them by.
    pub nickname: String,
    /// Their given name and surname, if the package says. No other page has it.
    pub full_name: Option<String>,
    /// The role they play.
    pub role: RoleSummary,
    /// Their team, if they have one.
    pub team: Option<TeamSummary>,
    /// Their age today.
    pub age: i16,
    /// The country they represent, such as `BR`.
    pub country: String,
    /// What they speak. The language they know best comes first.
    pub languages: Vec<SpokenLanguage>,
    /// How good they are at their role.
    pub ovr: Rating,
    /// The skills of a MOBA.
    pub moba_skills: Vec<SkillLine>,
    /// The skills that every genre has.
    pub general_skills: Vec<SkillLine>,
    /// The highest skills, as far as the user knows.
    pub best_skills: Vec<SkillLine>,
    /// How well they have played lately. Before the first match, they have none.
    pub form: Option<PlayerForm>,
    /// Their matches. The newest comes first.
    pub matches: Vec<PlayerMatch>,
    /// All those matches together.
    pub totals: MatchTotals,
    /// What the user has learned about them. Each talk teaches one of these.
    pub known: Vec<Description>,
    /// What only their own coach knows. A player of another team has none.
    pub own: Option<OwnPlayer>,
    /// The one before them in the order of their team.
    pub before: Option<Teammate>,
    /// The one after them.
    pub after: Option<Teammate>,
}

/// A language that someone speaks.
#[derive(Debug, PartialEq, Eq, Serialize, Type)]
pub struct SpokenLanguage {
    /// Its ISO 639 code, such as `pt`.
    pub code: String,
    /// How well they speak it.
    pub level: LanguageLevel,
}

/// What the user knows about a player of their own team.
#[derive(Debug, PartialEq, Eq, Serialize, Type)]
pub struct OwnPlayer {
    /// How they feel.
    pub morale: MoraleStep,
    /// How much they trust the user.
    pub trust: TrustStep,
    /// Their talks with the user.
    pub talks: Inbox,
}

/// Another player of the same team.
#[derive(Debug, PartialEq, Eq, Serialize, Type)]
pub struct Teammate {
    /// Their id.
    pub id: String,
    /// The name everyone knows them by.
    pub nickname: String,
}

/// How many skills the page shows first.
const BEST: usize = 4;

/// Shows one player, or nothing if there is none with this id.
///
/// # Errors
///
/// Returns an error if the save is damaged.
pub fn player_page(save: &mut impl Save, id: &str) -> Result<Option<PlayerPage>, BrokenSave> {
    let Some((id, GenreContent::Moba(content))) = find(save, id)? else {
        return Ok(None);
    };
    let found = content.players.get(&id);
    let Some((player, role)) = found.and_then(|one| Some((one, content.roles.get(&one.role)?)))
    else {
        return Ok(None);
    };
    let Now { today, team } = save.now()?;
    let is_own = player.team.as_ref() == Some(&team);
    let member = Member {
        id: &id,
        player,
        role,
        ovr: role.ovr(&player.skills),
    };
    let mut teams = KnownTeams::default();
    let ovr = if is_own {
        Rating::Exact(member.ovr)
    } else {
        let hidden = HiddenOvr::new(member.ovr, &id.to_string());
        Rating::Range(hidden.known_with(&save.effects()?))
    };
    let (general_skills, moba_skills) = skills::lines(&member, is_own);
    let history = matches::of(save, &id, &mut teams)?;
    let talks = save.talks()?;
    let (before, after) = match &player.team {
        Some(team) => neighbours(save, team, &id)?,
        None => (None, None),
    };
    let person = &player.person;
    Ok(Some(PlayerPage {
        nickname: person.nickname.to_string(),
        full_name: person.full_name.as_ref().map(ToString::to_string),
        role: RoleSummary::new(&member),
        team: match &player.team {
            Some(team) => Some(teams.summary(save, team)?),
            None => None,
        },
        age: person.age_on(today),
        country: person.country.as_str().to_owned(),
        languages: languages(person),
        ovr,
        best_skills: best(&general_skills, &moba_skills),
        general_skills,
        moba_skills,
        form: history.form,
        matches: history.matches,
        totals: history.totals,
        known: known_about(save, &talks, &id)?,
        own: if is_own { Some(own(save, &id)?) } else { None },
        before,
        after,
        id: id.to_string(),
    }))
}

/// The pictures of a player and their teammates. Someone without a team has none.
///
/// # Errors
///
/// Returns an error if the save is damaged.
pub fn player_pictures(save: &mut impl Save, id: &str) -> Result<Pictures, BrokenSave> {
    let Some((id, GenreContent::Moba(content))) = find(save, id)? else {
        return Ok(Pictures::new());
    };
    let player = content.players.get(&id);
    match player.and_then(|player| player.team.as_ref()) {
        Some(team) => Ok(addresses(&save.pictures_of(team)?)),
        None => Ok(Pictures::new()),
    }
}

fn find(save: &mut impl Save, id: &str) -> Result<Option<(PlayerId, GenreContent)>, BrokenSave> {
    let Ok(id) = id.parse() else {
        return Ok(None);
    };
    Ok(save.find_player(&id)?.map(|content| (id, content)))
}

fn languages(person: &Person) -> Vec<SpokenLanguage> {
    let mut all: Vec<_> = person.languages.iter().collect();
    all.sort_by_key(|(_, level)| Reverse(**level));
    let spoken = all.into_iter().map(|(language, level)| SpokenLanguage {
        code: language.as_str().to_owned(),
        level: (*level).into(),
    });
    spoken.collect()
}

/// By what the user sees. The order of the real numbers would say more.
fn best(general: &[SkillLine], moba: &[SkillLine]) -> Vec<SkillLine> {
    let mut all: Vec<&SkillLine> = moba.iter().chain(general).collect();
    all.sort_by_key(|line| Reverse(line.rating.most()));
    all.into_iter().take(BEST).cloned().collect()
}

fn own(save: &mut impl Save, id: &PlayerId) -> Result<OwnPlayer, BrokenSave> {
    let trust = save.trust()?.get(id).copied().unwrap_or(Trust::START);
    let mut talks = inbox(save)?;
    let name = id.to_string();
    for messages in [&mut talks.open, &mut talks.over] {
        messages.retain(|message| message.player.id == name);
    }
    Ok(OwnPlayer {
        morale: morale_of(&save.morale()?, id).into(),
        trust: trust.step().into(),
        talks,
    })
}

/// Who is beside a player in the list of their team.
fn neighbours(
    save: &mut impl Save,
    team: &TeamId,
    id: &PlayerId,
) -> Result<(Option<Teammate>, Option<Teammate>), BrokenSave> {
    let GenreContent::Moba(content) = save.players_of(team)?;
    let line_up = content.best_line_up(team);
    let all: Vec<&Member<'_>> = line_up.members().collect();
    let Some(place) = all.iter().position(|member| member.id == id) else {
        return Ok((None, None));
    };
    let at = |place: Option<usize>| {
        let member = all.get(place?)?;
        Some(Teammate {
            id: member.id.to_string(),
            nickname: member.player.person.nickname.to_string(),
        })
    };
    Ok((at(place.checked_sub(1)), at(place.checked_add(1))))
}
