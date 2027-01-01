// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::cmp::Reverse;
use std::collections::BTreeSet;

use domain::{Country, Estimate, Name, RegionId};
use moba::Member;
use serde::Serialize;
use specta::Type;

use crate::photo::MOST_MEGABYTES;
use crate::picture::pictures;
use crate::{GenreContent, Problem, RoleSummary, TeamSummary, World};

/// Everything a new coach can choose from.
#[derive(Debug, PartialEq, Eq, Serialize, Type)]
pub struct Offer {
    /// The packages of the world, in order.
    pub packages: Vec<PackageOffer>,
    /// The day of a start with the season, such as `2027-01-04`.
    pub season_start: String,
    /// The day of a start that builds the roster first.
    pub roster_start: String,
    /// The most characters that a coach's name can have.
    pub longest_name: u32,
    /// The ids of the pictures that come with the game.
    pub pictures: Vec<String>,
    /// The largest file that a picture of the user can be, in megabytes.
    pub largest_photo: u32,
    /// The code of every country, such as `BR`.
    pub countries: Vec<String>,
    /// What a coach can have done before.
    pub backgrounds: Vec<BackgroundOffer>,
    /// Every region that has a team.
    pub regions: Vec<RegionOffer>,
}

/// A package of the world.
#[derive(Debug, PartialEq, Eq, Serialize, Type)]
pub struct PackageOffer {
    /// Its id, such as `package:base`.
    pub id: String,
    /// The name people see.
    pub title: String,
    /// What others may do with it.
    pub licence: String,
}

/// What a coach can have done before.
#[derive(Debug, PartialEq, Eq, Serialize, Type)]
pub struct BackgroundOffer {
    /// Its id, such as `background:analyst`.
    pub id: String,
    /// The name its package gives it.
    pub name: String,
    /// What it means for a new coach.
    pub about: String,
    /// What it changes in a career. The good ones come first.
    pub effects: Vec<EffectOffer>,
}

/// Something small that a background changes, and what to say about it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
pub struct EffectOffer {
    /// What it changes.
    pub effect: Effect,
    /// Whether it helps the coach.
    pub is_plus: bool,
    /// Whether the game already has what it changes.
    pub is_built: bool,
}

impl From<domain::Effect> for EffectOffer {
    fn from(effect: domain::Effect) -> Self {
        Self {
            effect: effect.into(),
            is_plus: effect.is_plus(),
            is_built: effect.is_built(),
        }
    }
}

/// Something small that a background changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum Effect {
    /// The coach sees the close ranges of [`HiddenOvr`].
    CloseRivalRanges,
    /// The OVR ranges of players from solo queue are narrow.
    CloseSoloQueueRanges,
    /// The players trust the coach a little more at first.
    MoreTrust,
    /// The first 1on1s go a little better.
    BetterFirstTalks,
    /// Team talks work a little better.
    BetterTeamTalks,
    /// The board's mood drops more slowly after losses.
    PatientBoard,
    /// The team gains some fans when the coach joins.
    GainFans,
    /// The players trust the coach a little less at first.
    LessTrust,
    /// Players over 25 trust the coach a little less at first.
    LessTrustFromVeterans,
    /// Fewer teams offer the coach a job at first.
    FewerOffers,
    /// The news is harsher after bad results.
    HarsherNews,
    /// The board's mood drops faster after losses.
    ImpatientBoard,
    /// Losing streaks cost the team more fans.
    LoseFans,
}

impl From<domain::Effect> for Effect {
    fn from(effect: domain::Effect) -> Self {
        match effect {
            domain::Effect::CloseRivalRanges => Self::CloseRivalRanges,
            domain::Effect::CloseSoloQueueRanges => Self::CloseSoloQueueRanges,
            domain::Effect::MoreTrust => Self::MoreTrust,
            domain::Effect::BetterFirstTalks => Self::BetterFirstTalks,
            domain::Effect::BetterTeamTalks => Self::BetterTeamTalks,
            domain::Effect::PatientBoard => Self::PatientBoard,
            domain::Effect::GainFans => Self::GainFans,
            domain::Effect::LessTrust => Self::LessTrust,
            domain::Effect::LessTrustFromVeterans => Self::LessTrustFromVeterans,
            domain::Effect::FewerOffers => Self::FewerOffers,
            domain::Effect::HarsherNews => Self::HarsherNews,
            domain::Effect::ImpatientBoard => Self::ImpatientBoard,
            domain::Effect::LoseFans => Self::LoseFans,
        }
    }
}

/// A region and its teams.
#[derive(Debug, PartialEq, Eq, Serialize, Type)]
pub struct RegionOffer {
    /// Its id, such as `region:brazil`.
    pub id: String,
    /// The name its package gives it.
    pub name: String,
    /// The best team comes first.
    pub teams: Vec<TeamOffer>,
}

/// A team that needs a coach.
#[derive(Debug, PartialEq, Eq, Serialize, Type)]
pub struct TeamOffer {
    /// The team.
    pub team: TeamSummary,
    /// How good it may be. A team without players has none.
    pub ovr: Option<HiddenOvr>,
    /// Who would start, in the order of the roles.
    pub starters: Vec<StarterOffer>,
}

/// A player as someone outside the team knows them.
#[derive(Debug, PartialEq, Eq, Serialize, Type)]
pub struct StarterOffer {
    /// Their id.
    pub id: String,
    /// The name everyone knows them by.
    pub nickname: String,
    /// The role they play.
    pub role: RoleSummary,
    /// How good they may be.
    pub ovr: HiddenOvr,
}

/// What someone outside the team knows about an OVR.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
pub struct HiddenOvr {
    /// What most coaches know.
    pub usual: OvrRange,
    /// What a coach with [`Effect::CloseRivalRanges`] knows.
    pub close: OvrRange,
}

impl HiddenOvr {
    /// What a coach with these effects knows.
    pub(crate) fn known_with(self, effects: &BTreeSet<domain::Effect>) -> OvrRange {
        if effects.contains(&domain::Effect::CloseRivalRanges) {
            self.close
        } else {
            self.usual
        }
    }

    pub(crate) fn new(ovr: u32, id: &str) -> Self {
        let whose = format!("ovr {id}");
        Self {
            usual: Estimate::first(ovr, &whose).into(),
            close: Estimate::close(ovr, &whose).into(),
        }
    }
}

/// An OVR that isn't known exactly. Both ends are included.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
pub struct OvrRange {
    /// The lowest it can be.
    pub least: u32,
    /// The highest it can be.
    pub most: u32,
}

impl From<Estimate> for OvrRange {
    fn from(estimate: Estimate) -> Self {
        Self {
            least: estimate.least(),
            most: estimate.most(),
        }
    }
}

/// The world can't be used, so no career can start in it.
#[derive(Debug, PartialEq, Eq, Serialize, Type)]
pub struct NoWorld {
    /// What is wrong, in English, for a bug report.
    pub detail: String,
}

impl From<Vec<Problem>> for NoWorld {
    fn from(problems: Vec<Problem>) -> Self {
        Self {
            detail: format!("{problems:?}"),
        }
    }
}

/// Shows a world to someone who is about to start a career in it.
#[must_use]
pub fn offer(world: &World) -> Offer {
    Offer {
        packages: world
            .packages
            .iter()
            .map(|package| PackageOffer {
                id: package.id.to_string(),
                title: package.title.to_string(),
                licence: package.licence.to_string(),
            })
            .collect(),
        season_start: world.start.season().to_string(),
        roster_start: world.start.roster().to_string(),
        longest_name: u32::try_from(Name::MOST).unwrap_or(u32::MAX),
        pictures: pictures(),
        largest_photo: MOST_MEGABYTES,
        countries: Country::all()
            .map(|country| country.as_str().to_owned())
            .collect(),
        backgrounds: world
            .backgrounds
            .iter()
            .map(|(id, background)| BackgroundOffer {
                id: id.to_string(),
                name: background.name.to_string(),
                about: background.about.to_string(),
                effects: background
                    .effects
                    .iter()
                    .map(|effect| (*effect).into())
                    .collect(),
            })
            .collect(),
        regions: regions(world),
    }
}

fn regions(world: &World) -> Vec<RegionOffer> {
    let regions = world.regions.iter().map(|(id, region)| RegionOffer {
        id: id.to_string(),
        name: region.name.to_string(),
        teams: teams(world, id),
    });
    regions.filter(|region| !region.teams.is_empty()).collect()
}

fn teams(world: &World, region: &RegionId) -> Vec<TeamOffer> {
    let GenreContent::Moba(content) = &world.genre;
    let ours = world
        .teams
        .iter()
        .filter(|(_, team)| team.region == *region);
    let mut teams: Vec<TeamOffer> = ours
        .map(|(id, team)| {
            let line_up = content.best_line_up(id);
            let summary = TeamSummary::new(id, team, world.logos.get(id));
            TeamOffer {
                ovr: line_up.ovr().map(|ovr| HiddenOvr::new(ovr, &summary.id)),
                starters: line_up.starters.iter().map(starter).collect(),
                team: summary,
            }
        })
        .collect();
    // By what the user sees. The order of the real numbers would say more.
    teams.sort_by_key(|team| Reverse(team.ovr.map(|ovr| ovr.usual.most)));
    teams
}

fn starter(member: &Member<'_>) -> StarterOffer {
    let id = member.id.to_string();
    StarterOffer {
        ovr: HiddenOvr::new(member.ovr, &id),
        id,
        nickname: member.player.person.nickname.to_string(),
        role: RoleSummary::new(member),
    }
}

#[cfg(test)]
mod tests {
    use super::{BackgroundOffer, Effect, EffectOffer, HiddenOvr, OvrRange, PackageOffer, offer};
    use crate::test_world::world;

    #[test]
    fn an_offer_has_what_a_new_coach_chooses_from() {
        let offer = offer(&world());
        let package = PackageOffer {
            id: "package:base".to_owned(),
            title: "A world".to_owned(),
            licence: "CC-BY-4.0".to_owned(),
        };
        assert_eq!(offer.packages, [package]);
        assert_eq!(offer.longest_name, 40);
        assert_eq!(offer.countries.len(), domain::Country::all().count());
        assert_eq!(offer.pictures.first().unwrap(), "picture:coach_1");
        assert_eq!(offer.largest_photo, 20);
        assert_eq!(offer.season_start, "2027-01-04");
        assert_eq!(offer.roster_start, "2026-11-16");
        // The one that helps is also the one that is built.
        let effect = |effect, is_plus| EffectOffer {
            effect,
            is_plus,
            is_built: is_plus,
        };
        let analyst = BackgroundOffer {
            id: "background:analyst".to_owned(),
            name: "Analyst".to_owned(),
            about: "Known by coaches.".to_owned(),
            effects: vec![
                effect(Effect::CloseRivalRanges, true),
                effect(Effect::LessTrust, false),
            ],
        };
        assert_eq!(offer.backgrounds, [analyst]);
    }

    #[test]
    fn a_region_without_teams_is_not_offered() {
        let regions = offer(&world()).regions;
        let names: Vec<&str> = regions.iter().map(|region| &*region.name).collect();
        assert_eq!(names, ["Brazil"]);
    }

    /// The real numbers are 80 for the strong team, and 60 for the weak one.
    #[test]
    fn a_team_and_its_starters_have_ranges() {
        let regions = offer(&world()).regions;
        let teams = &regions.first().unwrap().teams;
        let names: Vec<&str> = teams.iter().map(|team| &*team.team.name).collect();
        assert_eq!(names, ["Strong", "Weak", "Empty"]);
        let has = |hidden: HiddenOvr, ovr| {
            let is = |range: OvrRange, wide| {
                range.most - range.least + 1 == wide && (range.least..=range.most).contains(&ovr)
            };
            is(hidden.usual, 5) && is(hidden.close, 3)
        };
        let [strong, weak, empty] = &teams[..] else {
            panic!("three teams");
        };
        assert!(has(strong.ovr.unwrap(), 80));
        assert!(has(weak.ovr.unwrap(), 60));
        assert_eq!(empty.ovr, None);
        let starter = strong.starters.first().unwrap();
        assert_eq!((&*starter.nickname, &*starter.role.name), ("Ana", "Mid"));
        assert!(has(starter.ovr, 80));
        assert_eq!(strong.starters.len(), 1);
    }
}
