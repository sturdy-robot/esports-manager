// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What comes below an article about the user's own team.

use serde::Serialize;
use specta::Type;

use super::{ArticlePlayer, NewsArchive};
use crate::taunts::{OpenTaunt, Side, open_taunt, talks_left};
use crate::{Action, Approach, BrokenSave, Outcome, Reaction, Stand, TeamSummary};

/// How many different ways a player has to say each thing.
const WORDINGS: u32 = 3;

/// What an article means for the user's team.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum ArticleAside {
    /// A rival provoked one of the user's players.
    Target(TargetAside),
    /// One of the user's players provoked a rival.
    Talker(TalkerAside),
}

/// How one of the user's players took it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct TargetAside {
    /// The one who was provoked. Nobody if it was about the whole team.
    pub player: Option<ArticlePlayer>,
    /// The name of the rival who did it.
    pub rival: String,
    /// The day of the match ahead. Without one, the rival did it after winning.
    pub day: Option<String>,
    /// How they took it.
    pub reaction: Reaction,
    /// Which of the wordings the player uses, from 0 to 2.
    pub wording: u32,
    /// Whether the user can talk to them about it.
    pub talk: TalkAbout,
}

/// The talk with someone who was provoked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum TalkAbout {
    /// The user can start it.
    Ready,
    /// The user can't start more talks today.
    NoneLeft,
    /// It is over.
    Over {
        /// What the user did.
        approach: Approach,
        /// What came of it.
        outcome: Outcome,
    },
}

/// What one of the user's players started.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct TalkerAside {
    /// The one who did it.
    pub player: ArticlePlayer,
    /// The team of the rival.
    pub rivals: TeamSummary,
    /// The day of the match ahead. Without one, they did it after winning.
    pub day: Option<String>,
    /// Whether the other team will want revenge.
    pub will_want_revenge: bool,
    /// Which of the wordings the player uses, from 0 to 2.
    pub wording: u32,
    /// For how many days they provoke nobody if the user asks them to tone it down.
    pub quiet_days: u8,
    /// What the user told them, if they did.
    pub stand: Option<Stand>,
}

pub(super) fn read(
    save: &mut impl NewsArchive,
    article: u32,
) -> Result<Option<ArticleAside>, BrokenSave> {
    let Some(OpenTaunt {
        kept,
        match_day,
        side,
    }) = open_taunt(save, article)?
    else {
        return Ok(None);
    };
    let about = kept.about;
    let action = kept.response.map(|response| response.action);
    let (talker, rival) = (&about.talker.0, &about.rival.0);
    let (talker, rival) = (
        super::facts::article_player(talker, &save.player(talker)?),
        super::facts::article_player(rival, &save.player(rival)?),
    );
    let (day, wording) = (match_day.map(|day| day.to_string()), article % WORDINGS);
    let aside = match side {
        Side::Target => ArticleAside::Target(TargetAside {
            player: (!about.is_about_team).then_some(rival),
            rival: talker.nickname,
            day,
            reaction: about.reaction.into(),
            wording,
            talk: talk(save, action)?,
        }),
        Side::Talker => {
            let (team, logo) = save.team(&about.rival.1)?;
            ArticleAside::Talker(TalkerAside {
                player: talker,
                rivals: TeamSummary::new(&about.rival.1, &team, logo.as_ref()),
                day,
                will_want_revenge: about.reaction == domain::Reaction::Motivated,
                wording,
                quiet_days: domain::QUIET_DAYS,
                stand: match action {
                    Some(Action::Stand(stand)) => Some(stand.into()),
                    Some(Action::Talk(_)) | None => None,
                },
            })
        }
    };
    Ok(Some(aside))
}

fn talk(save: &mut impl NewsArchive, action: Option<Action>) -> Result<TalkAbout, BrokenSave> {
    let (talks, today) = (save.talks()?, save.now()?.today);
    if let Some(Action::Talk(number)) = action {
        let kept = talks.iter().find(|kept| kept.number == number);
        let ending = kept.and_then(|kept| kept.ending);
        let over = ending.and_then(|ending| {
            Some(TalkAbout::Over {
                approach: ending.approach?.into(),
                outcome: ending.outcome.into(),
            })
        });
        return over.ok_or_else(|| BrokenSave {
            detail: format!("talk {number} about a provocation isn't over"),
        });
    }
    Ok(if talks_left(&talks, today) == 0 {
        TalkAbout::NoneLeft
    } else {
        TalkAbout::Ready
    })
}
