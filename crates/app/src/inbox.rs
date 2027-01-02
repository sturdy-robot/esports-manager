// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The players who wait for an answer, and what came of the others.

use std::collections::BTreeMap;

use domain::{PlayerId, Trust};
use serde::Serialize;
use specta::Type;

use crate::career::KnownTeams;
use crate::feelings::morale_of;
use crate::squad::MoraleStep;
use crate::{
    Approach, BrokenSave, Description, GenreContent, KeptTalk, Outcome, RoleSummary, Save,
    TeamSummary, Topic, TrustStep,
};

/// How many different ways a player has to bring up each topic.
const WORDINGS: u32 = 3;

/// The user's messages.
#[derive(Debug, PartialEq, Eq, Serialize, Type)]
pub struct Inbox {
    /// The ones that wait for an answer. The one that ends first comes first.
    pub open: Vec<Message>,
    /// The ones that are over. The newest comes first.
    pub over: Vec<Message>,
}

/// A player who wants to talk.
#[derive(Debug, PartialEq, Eq, Serialize, Type)]
pub struct Message {
    /// Names it in this career. The first one is 1.
    pub number: u32,
    /// Who it is from.
    pub player: MessagePlayer,
    /// What it is about.
    pub topic: Topic,
    /// Which of the wordings of the topic the player uses, from 0 to 2.
    pub wording: u32,
    /// The other team of the last match.
    pub rival: TeamSummary,
    /// The day it arrived.
    pub asked: String,
    /// The last day to answer.
    pub last_day: String,
    /// Whether that is today.
    pub is_last_day: bool,
    /// How it ended, if it did.
    pub ending: Option<MessageEnding>,
}

/// Who a message is from, as the user knows them today.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct MessagePlayer {
    /// Their id, such as `player:pavio`.
    pub id: String,
    /// The name everyone knows them by.
    pub nickname: String,
    /// The role they play.
    pub role: RoleSummary,
    /// How they feel.
    pub morale: MoraleStep,
    /// How much they trust the user.
    pub trust: TrustStep,
    /// What the user has learned about them. Each talk teaches one of these.
    pub known: Vec<Description>,
}

/// What came of a message.
#[derive(Debug, PartialEq, Eq, Serialize, Type)]
pub struct MessageEnding {
    /// The day it ended.
    pub day: String,
    /// What the user did. Nothing means that they never answered.
    pub approach: Option<Approach>,
    /// What came of it.
    pub outcome: Outcome,
}

/// Shows the user's messages.
///
/// # Errors
///
/// Returns an error if the save is damaged.
pub fn inbox(save: &mut impl Save) -> Result<Inbox, BrokenSave> {
    let talks = save.talks()?;
    let mut reader = Reader {
        players: players(save, &talks)?,
        teams: KnownTeams::default(),
        today: save.now()?.today,
    };
    let mut messages = Vec::new();
    for talk in &talks {
        messages.extend(reader.message(save, talk)?);
    }
    let (mut over, open): (Vec<Message>, Vec<Message>) = messages
        .into_iter()
        .partition(|message| message.ending.is_some());
    over.reverse();
    Ok(Inbox { open, over })
}

struct Reader {
    players: BTreeMap<PlayerId, MessagePlayer>,
    teams: KnownTeams,
    today: domain::Date,
}

impl Reader {
    /// A message from someone who left the team isn't the user's any more.
    fn message(
        &mut self,
        save: &mut impl Save,
        kept: &KeptTalk,
    ) -> Result<Option<Message>, BrokenSave> {
        let KeptTalk {
            number,
            talk,
            ending,
        } = kept;
        let Some(player) = self.players.get(&talk.player).cloned() else {
            return Ok(None);
        };
        let rival = self.teams.summary(save, &talk.rival)?;
        let last_day = talk.last_day();
        Ok(Some(Message {
            number: *number,
            player,
            topic: talk.topic.into(),
            wording: number % WORDINGS,
            rival,
            asked: talk.asked.to_string(),
            last_day: last_day.to_string(),
            is_last_day: last_day == self.today,
            ending: ending.map(|ending| MessageEnding {
                day: ending.day.to_string(),
                approach: ending.approach.map(Approach::from),
                outcome: ending.outcome.into(),
            }),
        }))
    }
}

/// Everyone of the user's team who ever asked for a talk.
fn players(
    save: &mut impl Save,
    talks: &[KeptTalk],
) -> Result<BTreeMap<PlayerId, MessagePlayer>, BrokenSave> {
    let team = save.now()?.team;
    let GenreContent::Moba(content) = save.players_of(&team)?;
    let (morale, trust) = (save.morale()?, save.trust()?);
    let mut players = BTreeMap::new();
    for member in content.best_line_up(&team).members() {
        if !talks.iter().any(|kept| kept.talk.player == *member.id) {
            continue;
        }
        let trust = trust.get(member.id).copied().unwrap_or(Trust::START);
        let player = MessagePlayer {
            id: member.id.to_string(),
            nickname: member.player.person.nickname.to_string(),
            role: RoleSummary::new(member),
            morale: morale_of(&morale, member.id).into(),
            trust: trust.step().into(),
            known: known_about(save, talks, member.id)?,
        };
        players.insert(member.id.clone(), player);
    }
    Ok(players)
}

/// What the user learned about a player. Each talk that they answered teaches
/// one thing, and what stands out most comes first.
pub(crate) fn known_about(
    save: &mut impl Save,
    talks: &[KeptTalk],
    player: &PlayerId,
) -> Result<Vec<Description>, BrokenSave> {
    let is_lesson = |kept: &&KeptTalk| {
        let ending = kept.ending.as_ref();
        kept.talk.player == *player && ending.is_some_and(|ending| ending.approach.is_some())
    };
    let lessons = talks.iter().filter(is_lesson).count();
    let all = save.personality(player)?.descriptions().into_iter();
    Ok(all.take(lessons).map(Description::from).collect())
}

#[cfg(test)]
mod tests {
    use domain::{Morale, Trust};

    use super::{Message, inbox};
    use crate::save::fake::{Broken, OneTeam, broken, personality};
    use crate::test_world::{content, player, world};
    use crate::{
        Approach, Description, Ending, KeptTalk, MoraleStep, Outcome, Talk, Topic, TrustStep,
    };

    fn talk(number: u32, who: &str, asked: &str) -> KeptTalk {
        KeptTalk {
            number,
            talk: Talk {
                player: format!("player:{who}").parse().unwrap(),
                topic: domain::Topic::SurpriseWin,
                rival: "team:strong".parse().unwrap(),
                asked: asked.parse().unwrap(),
            },
            ending: None,
        }
    }

    /// The same talk after the user answered it, or didn't.
    fn over(kept: KeptTalk, approach: Option<Approach>) -> KeptTalk {
        let ending = Ending {
            day: kept.talk.asked,
            approach: approach.map(Into::into),
            outcome: domain::Outcome::Cold,
        };
        KeptTalk {
            ending: Some(ending),
            ..kept
        }
    }

    /// Today is 10 February.
    fn save(talks: Vec<KeptTalk>) -> OneTeam {
        let mut save = OneTeam::us(
            None,
            content([
                ("player:ana", player("Ana", "2006-03-14", "team:us", 80)),
                ("player:bia", player("Bia", "2006-03-14", "team:us", 70)),
            ]),
        );
        let ana = || "player:ana".parse().unwrap();
        save.rivals = world().teams;
        save.personalities = [(ana(), personality([50, 75, 99, 1, 50, 50]))].into();
        save.trust = [(ana(), Trust::new(62).unwrap())].into();
        save.morale = [(ana(), Morale::new(15).unwrap())].into();
        save.talks = talks;
        save
    }

    fn numbers(messages: &[Message]) -> Vec<u32> {
        messages.iter().map(|message| message.number).collect()
    }

    // spec: NEWS-002
    #[test]
    fn a_message_has_what_the_user_needs_to_answer_it() {
        let inbox = inbox(&mut save(vec![talk(1, "ana", "2027-02-08")])).unwrap();
        assert_eq!((inbox.open.len(), inbox.over.len()), (1, 0));
        let message = &inbox.open[0];
        assert_eq!((message.topic, message.wording), (Topic::SurpriseWin, 1));
        assert_eq!(message.rival.name, "Strong");
        let days = (&*message.asked, &*message.last_day, message.is_last_day);
        assert_eq!(days, ("2027-02-08", "2027-02-10", true));
        let player = &message.player;
        assert_eq!((&*player.id, &*player.nickname), ("player:ana", "Ana"));
        assert_eq!(player.role.name, "Mid");
        let feels = (player.morale, player.trust);
        assert_eq!(feels, (MoraleStep::VeryLow, TrustStep::Good));
        // The user doesn't know them yet.
        assert_eq!(player.known, []);
    }

    #[test]
    fn each_answered_talk_teaches_one_thing() {
        let known = |talks: Vec<KeptTalk>| {
            let mut save = save(talks);
            inbox(&mut save).unwrap().over[0].player.known.clone()
        };
        let listened = Some(Approach::Listen);
        let day = "2027-02-01";
        let one = known(vec![over(talk(1, "ana", day), listened)]);
        assert_eq!(one, [Description::HotHeaded]);
        // Ignoring someone teaches nothing, and neither does another player.
        let others = [
            over(talk(2, "ana", day), None),
            over(talk(3, "bia", day), listened),
        ];
        let with_others = [vec![over(talk(1, "ana", day), listened)], others.to_vec()].concat();
        let inbox = inbox(&mut save(with_others)).unwrap();
        assert_eq!(inbox.over[2].player.known, [Description::HotHeaded]);
        // Nobody can be known better than they are.
        let all = known(
            (1..=5)
                .map(|number| over(talk(number, "ana", day), listened))
                .collect(),
        );
        let expected = [
            Description::HotHeaded,
            Description::LaidBack,
            Description::Loyal,
        ];
        assert_eq!(all, expected);
    }

    #[test]
    fn the_newest_ending_comes_first() {
        let inbox = inbox(&mut save(vec![
            over(talk(1, "ana", "2027-01-20"), None),
            over(talk(2, "bia", "2027-01-30"), Some(Approach::BeDirect)),
            talk(3, "bia", "2027-02-10"),
        ]))
        .unwrap();
        assert_eq!(
            (numbers(&inbox.open), numbers(&inbox.over)),
            (vec![3], vec![2, 1])
        );
        assert!(!inbox.open[0].is_last_day);
        let endings: Vec<_> = inbox
            .over
            .iter()
            .map(|message| {
                let ending = message.ending.as_ref().unwrap();
                (&*ending.day, ending.approach, ending.outcome)
            })
            .collect();
        let expected = [
            ("2027-01-30", Some(Approach::BeDirect), Outcome::Cold),
            ("2027-01-20", None, Outcome::Cold),
        ];
        assert_eq!(endings, expected);
    }

    #[test]
    fn someone_who_left_the_team_has_no_message() {
        let inbox = inbox(&mut save(vec![talk(1, "caio", "2027-02-10")])).unwrap();
        assert_eq!(inbox.open, []);
    }

    #[test]
    fn a_damaged_save_has_no_inbox() {
        assert_eq!(inbox(&mut Broken), Err(broken()));
    }
}
