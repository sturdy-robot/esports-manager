// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The two players of a provocation, and how they are chosen.

use domain::{
    Chance, Date, History, Meeting, Personality, PlayerId, QUIET_DAYS, Reaction, Rivalry, Stand,
    TARGET_REST, TAUNT_DAYS, TAUNT_REST, Taunt, TeamId, answers_taunt, days_before, taunt_weight,
};
use rand::Rng;

use super::league::{Next, history};
use super::{AboutTaunt, Action};
use crate::random::weighted;
use crate::{BrokenSave, DueMatch, GenreContent, Save};

/// Most taunts are about one player.
const ABOUT_TEAM: u32 = 250;

/// A player who could provoke the one they play against.
#[derive(Debug, Clone)]
pub(super) struct Duel {
    next: DueMatch,
    talker: Side,
    rival: Side,
    history: History,
    /// How their last match ended, from the winner's side.
    last_score: Option<(u8, u8)>,
    is_final: bool,
    is_talker_second: bool,
    weight: u64,
}

#[derive(Debug, Clone)]
struct Side {
    player: PlayerId,
    team: TeamId,
    personality: Personality,
}

/// A player who provokes a rival today, and everything that an article needs.
pub(crate) struct Provocation {
    pub(crate) about: AboutTaunt,
    /// The day of the match.
    pub(crate) day: Date,
    pub(crate) taunt: Taunt,
    /// How the last match between the two teams ended, from the winner's side.
    pub(crate) last_score: Option<(u8, u8)>,
    /// What both players are like.
    pub(crate) personalities: [Personality; 2],
    /// Whether the rival says something too.
    pub(crate) does_answer: bool,
}

/// Everyone who could provoke the one they play against in this match.
pub(super) fn duels(save: &mut dyn Save, next: &Next) -> Result<Vec<Duel>, BrokenSave> {
    let (first, second) = &next.due.game.teams;
    let (GenreContent::Moba(one), GenreContent::Moba(other)) =
        (save.players_of(first)?, save.players_of(second)?);
    let facing = one.best_line_up(first).facing(&other.best_line_up(second));
    let past = history(save, (first, second))?;
    let last_score = past.first().map(|past| {
        let (one, other) = past.score.games();
        (one.max(other), one.min(other))
    });
    let history_of = |team: &TeamId| {
        let meetings = past.iter().map(|past| past.seen_by(team));
        History::new(&meetings.collect::<Vec<Meeting>>())
    };
    let histories = (history_of(first), history_of(second));
    let mut all = Vec::new();
    for (one, other) in facing {
        let mut side = |player: PlayerId, team: &TeamId| {
            Ok::<_, BrokenSave>(Side {
                personality: save.personality(&player)?,
                player,
                team: team.clone(),
            })
        };
        let (one, other) = (side(one, first)?, side(other, second)?);
        let duel = |talker: &Side, rival: &Side, history: History, is_talker_second| {
            let rivalry = Rivalry {
                is_close: next.is_close,
                has_lost_last: history.has_won_last == Some(false),
                always_wins: history.always_wins(),
            };
            Duel {
                next: next.due.clone(),
                weight: taunt_weight(&talker.personality, rivalry),
                talker: talker.clone(),
                rival: rival.clone(),
                history,
                last_score,
                is_final: next.is_final,
                is_talker_second,
            }
        };
        all.push(duel(&one, &other, histories.0, false));
        all.push(duel(&other, &one, histories.1, true));
    }
    Ok(all)
}

/// A provocation from this many days ago can still keep someone quiet, because the
/// coach can ask for that until the match.
const LOOK_BACK: u8 = QUIET_DAYS + TAUNT_DAYS;

/// Chooses who does it. Nobody does it again too soon, no team is the target again
/// too soon, and two players do it only once before the same match.
pub(super) fn choose(
    save: &mut dyn Save,
    mut all: Vec<Duel>,
    today: Date,
    random: &mut impl Rng,
) -> Result<Option<Duel>, BrokenSave> {
    let recent = save.taunts(days_before(today, LOOK_BACK))?;
    all.retain(|duel| {
        !recent.iter().any(|kept| {
            let one = &kept.about;
            let is_within = |day: Date, days| day > days_before(today, days);
            let is_target = one.rival.1 == duel.rival.team;
            let is_same = one.talker.0 == duel.talker.player;
            let has_to_be_quiet = kept.response.is_some_and(|response| {
                response.action == Action::Stand(Stand::ToneDown)
                    && is_within(response.day, QUIET_DAYS)
            });
            let is_answer = one.next == duel.next.id
                && one.talker.0 == duel.rival.player
                && one.rival.0 == duel.talker.player;
            is_answer
                || (is_same && (has_to_be_quiet || is_within(kept.day, TAUNT_REST)))
                || (is_target && is_within(kept.day, TARGET_REST))
        })
    });
    let weights: Vec<u64> = all.iter().map(|duel| duel.weight).collect();
    Ok(weighted(&weights, random).map(|place| all.swap_remove(place)))
}

impl Duel {
    /// What they say is about a whole team when theirs always wins against it.
    pub(super) fn provoke(self, moods: &mut impl Rng) -> Provocation {
        let is_about_team =
            self.history.always_wins() || Chance::out_of_1000(ABOUT_TEAM).happens(moods);
        let Side { personality, .. } = &self.rival;
        let reaction = if is_about_team {
            Reaction::Motivated
        } else {
            Reaction::draw(personality, moods)
        };
        Provocation {
            taunt: Taunt {
                is_about_team,
                history: self.history,
                is_final: self.is_final,
            },
            day: self.next.game.date,
            last_score: self.last_score,
            does_answer: answers_taunt(personality, moods),
            personalities: [self.talker.personality, self.rival.personality],
            about: AboutTaunt {
                next: self.next.id,
                talker: (self.talker.player, self.talker.team),
                rival: (self.rival.player, self.rival.team),
                is_about_team,
                is_talker_second: self.is_talker_second,
                reaction,
            },
        }
    }
}
