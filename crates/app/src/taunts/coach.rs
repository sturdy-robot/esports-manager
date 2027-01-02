// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What the coach does about a provocation.

use domain::{
    Approach, Date, Moment, PlayerId, Reaction, Stand, TALKS_A_DAY, TAUNT_DAYS, Topic, days_before,
    days_later,
};

use super::{Action, KeptTaunt, Response};
use crate::feelings::Feelings;
use crate::random::stream;
use crate::talks::hold;
use crate::{BrokenSave, KeptTalk, MatchId, NotMoved, Save, Step, Talk, Timeline};

/// A provocation that the coach's team is part of. One before a match is open until
/// that match is over, and one after a win until the team plays again.
pub(crate) struct OpenTaunt {
    pub(crate) kept: KeptTaunt,
    pub(crate) next: NextMeeting,
    pub(crate) side: Side,
}

/// When the two teams play against each other again, as far as anyone knows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum NextMeeting {
    On(Date),
    /// It can still happen in this split.
    Perhaps,
    /// The split is over.
    NotThisSplit,
}

/// Where the coach's player stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Side {
    /// They provoked the other one.
    Talker,
    /// The other one provoked them.
    Target,
}

/// The provocation in this article, if the coach can still do something about it
/// or see what they did.
pub(crate) fn open_taunt(
    save: &mut dyn Save,
    article: u32,
) -> Result<Option<OpenTaunt>, BrokenSave> {
    let now = save.now()?;
    let last = save.last_results(&now.team, 1)?;
    let last = last.first().map(|(game, _)| game.date);
    let soon = days_before(now.today, TAUNT_DAYS);
    let recent = save.taunts(last.map_or(soon, |last| last.min(soon)))?;
    let Some(kept) = recent.into_iter().find(|one| one.article == article) else {
        return Ok(None);
    };
    let side = if kept.about.talker.1 == now.team {
        Side::Talker
    } else if kept.about.rival.1 == now.team {
        Side::Target
    } else {
        return Ok(None);
    };
    let of_match = &kept.about.of_match;
    let next = match kept.about.moment {
        Moment::BeforeMatch => day_of(save, now.today, of_match)?.map(NextMeeting::On),
        Moment::AfterWin if last > Some(kept.day) => None,
        // The next matches are saved together with the results that lead to them,
        // so a split that goes on always has one without a score.
        Moment::AfterWin => Some(
            if save
                .matches(&of_match.tournament, &of_match.split)?
                .iter()
                .any(|one| one.score.is_none())
            {
                NextMeeting::Perhaps
            } else {
                NextMeeting::NotThisSplit
            },
        ),
    };
    Ok(next.map(|next| OpenTaunt { kept, next, side }))
}

/// The day of a match that nobody has played yet.
fn day_of(save: &mut dyn Save, today: Date, wanted: &MatchId) -> Result<Option<Date>, BrokenSave> {
    for day in (0..=TAUNT_DAYS).map(|days| days_later(today, days)) {
        if save.due_on(day)?.iter().any(|due| due.id == *wanted) {
            return Ok(Some(day));
        }
    }
    Ok(None)
}

/// How many talks the coach can still start today.
pub(crate) fn talks_left(talks: &[KeptTalk], today: Date) -> usize {
    let own = talks.iter().filter(|kept| {
        let Talk { topic, asked, .. } = &kept.talk;
        topic.is_up_to_coach() && *asked == today
    });
    TALKS_A_DAY.saturating_sub(own.count())
}

/// Talks to the player whom a rival provoked in this article. The coach can do it
/// once, and only when it was about that player. Otherwise this does nothing.
///
/// # Errors
///
/// Returns the reason if the talk wasn't kept.
pub fn talk_about(
    career: &impl Timeline,
    article: u32,
    approach: Approach,
) -> Result<(), NotMoved> {
    career.advance(&mut |save| {
        let today = save.now()?.today;
        let Some(about) = open_taunt(save, article)?.and_then(OpenTaunt::target) else {
            return Ok(None);
        };
        let talks = save.talks()?;
        if talks_left(&talks, today) == 0 {
            return Ok(None);
        }
        let (player, reaction, rival) = about;
        let talk = Talk {
            player,
            topic: if reaction == Reaction::Hurt {
                Topic::HurtByRival
            } else {
                Topic::Provoked
            },
            rival,
            asked: today,
        };
        let number = talks.last().map_or(1, |last| last.number + 1);
        let mut feelings = Feelings::read(save)?;
        let ending = hold(save, (number, &talk), approach, &mut feelings)?;
        let response = Response {
            day: today,
            action: Action::Talk(number),
        };
        let held = KeptTalk {
            number,
            talk,
            ending: Some(ending),
        };
        Ok(Some(Step {
            held: Some(held),
            response: Some((article, response)),
            ..feelings.step(today)
        }))
    })
}

/// Tells the player who provoked a rival in this article what the coach thinks of
/// it. The coach can do it once. Otherwise this does nothing.
///
/// # Errors
///
/// Returns the reason if it wasn't kept.
pub fn stand_by(career: &impl Timeline, article: u32, stand: Stand) -> Result<(), NotMoved> {
    career.advance(&mut |save| {
        let today = save.now()?.today;
        let Some(player) = open_taunt(save, article)?.and_then(OpenTaunt::talker) else {
            return Ok(None);
        };
        let mut random = stream(save.seed()?, &format!("stand:{article}"));
        let mut feelings = Feelings::read(save)?;
        feelings.after_stand(&player, stand, &mut random);
        let response = Response {
            day: today,
            action: Action::Stand(stand),
        };
        Ok(Some(Step {
            response: Some((article, response)),
            ..feelings.step(today)
        }))
    })
}

impl OpenTaunt {
    /// Whom the coach can talk to about it, how they took it, and the rival's team.
    fn target(self) -> Option<(PlayerId, Reaction, domain::TeamId)> {
        let Self { kept, side, .. } = self;
        let about = kept.about;
        let can_talk = side == Side::Target && !about.is_about_team && kept.response.is_none();
        can_talk.then_some((about.rival.0, about.reaction, about.talker.1))
    }

    /// Who did it, while the coach hasn't said anything.
    fn talker(self) -> Option<PlayerId> {
        let Self { kept, side, .. } = self;
        let can_speak = side == Side::Talker && kept.response.is_none();
        can_speak.then_some(kept.about.talker.0)
    }
}
