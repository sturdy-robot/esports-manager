// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Writes the articles of a day.

use std::collections::BTreeSet;

use domain::{
    Candidate, Date, Draft, Fit, NewsKind, Party, PlayerId, PortalId, RegionId, Storyline,
    StorylineId, Subject, TeamId, Tone, compose, satire, scene_for, who, worth_telling,
};
use rand_chacha::ChaCha8Rng;

use super::filler::Filler;
use super::scoop::MatchScoop;
use super::{Article, ArticleContent, MatchArticle, NewsChoices, UsedStoryline, Won};
use crate::news_fact::NewsFact;
use crate::{BrokenSave, Save};

/// Writes the articles of a day. Those of the same day also take turns.
pub(super) struct Desk {
    today: Date,
    pub(super) random: ChaCha8Rng,
    pub(super) choices: NewsChoices,
    pub(super) articles: Vec<Article>,
}

impl Desk {
    /// Brings the portals that the user reads: the ones of the region where they
    /// work, and those for the whole world.
    pub(super) fn open(
        save: &mut dyn Save,
        today: Date,
        random: ChaCha8Rng,
    ) -> Result<Self, BrokenSave> {
        let now = save.now()?;
        let (team, _) = save.team(&now.team)?;
        let mut choices = save.news_choices()?;
        let is_read =
            |region: &Option<RegionId>| region.as_ref().is_none_or(|of| *of == team.region);
        choices.portals.retain(|_, region| is_read(region));
        let portals: BTreeSet<&PortalId> = choices.portals.keys().collect();
        let excerpts = &mut choices.excerpts;
        excerpts.retain(|_, one| portals.contains(&one.rule.portal));
        choices
            .satire
            .retain(|_, (portal, _)| portals.contains(portal));
        Ok(Self {
            today,
            random,
            choices,
            articles: Vec::new(),
        })
    }

    /// Writes about a match, if a portal has words for it.
    pub(super) fn write(&mut self, result: &Won<'_>, scoop: &MatchScoop<'_>, tone: Tone) {
        let choices = &self.choices;
        let fits = |facts: &[NewsFact]| {
            let subject = who(facts, scoop, &BTreeSet::new())?;
            let run = facts.iter().find_map(|fact| scoop.run(*fact));
            Some(Fit { subject, run })
        };
        let told =
            |id: &StorylineId, storyline: &Storyline<NewsFact>, player: &Option<PlayerId>| {
                let team = team_of(storyline, player.as_ref(), (result, scoop));
                choices.told.get(&(id.clone(), team)).copied()
            };
        let worth = worth_telling(&choices.storylines, fits, told, &mut self.random);
        let lines: Vec<(StorylineId, Vec<NewsFact>)> = worth
            .iter()
            .filter_map(|(id, _)| {
                let storyline = choices.storylines.get(id)?;
                Some(((*id).clone(), storyline.facts().to_vec()))
            })
            .collect();
        let Some(draft) = compose(choices.words(), &lines, scoop, tone, &mut self.random) else {
            return;
        };
        let is_told = |of: &StorylineId| {
            let used = draft.passages.iter();
            let mut rules = used.filter_map(|one| Some(&choices.excerpts.get(&one.excerpt)?.rule));
            rules.any(|rule| matches!(&rule.subject, Subject::Storyline(id) if id == of))
        };
        // The lead is the first one that the portal can tell.
        let told = (0..).zip(&worth);
        let told = told.filter(|(place, (id, _))| draft.lead == Some(*place) || is_told(id));
        let storylines = told.filter_map(|(_, (id, fit))| {
            let storyline = choices.storylines.get(id)?;
            Some(UsedStoryline {
                id: (*id).clone(),
                team: team_of(storyline, fit.subject.as_ref(), (result, scoop)),
                run: fit.run.and_then(|run| u32::try_from(run).ok()),
            })
        });
        let storylines = storylines.collect();
        let Draft {
            portal,
            about,
            passages,
            ..
        } = draft;
        let filler = Filler {
            choices,
            lines: &lines,
            scoop,
        };
        let random = &mut self.random;
        let excerpts = passages.into_iter();
        let excerpts = excerpts.filter_map(|one| filler.passage(one, random));
        let content = ArticleContent::Match(MatchArticle {
            about: result.about(),
            excerpts: excerpts.collect(),
            storylines,
        });
        self.print(portal, content, NewsKind::Results, &about);
    }

    /// Writes satire, if the world has any.
    pub(super) fn joke(&mut self) {
        let stories = self.choices.satire.iter();
        let stories = stories.map(|(id, (_, last_used))| Candidate {
            id,
            thing: (),
            last_used: *last_used,
        });
        let Some(story) = satire(stories, &mut self.random).cloned() else {
            return;
        };
        let Some((portal, _)) = self.choices.satire.get(&story).cloned() else {
            return;
        };
        self.print(portal, ArticleContent::Satire(story), NewsKind::Satire, &[]);
    }

    pub(super) fn print(
        &mut self,
        portal: PortalId,
        content: ArticleContent,
        kind: NewsKind,
        about: &[NewsFact],
    ) {
        let scenes = self.choices.scenes.iter();
        let scenes = scenes.map(|(id, (scene, last_used))| Candidate {
            id,
            thing: scene,
            last_used: *last_used,
        });
        let article = Article {
            day: self.today,
            portal,
            scene: scene_for(scenes, kind, about, &mut self.random).cloned(),
            content,
        };
        self.choices.note(&article);
        self.articles.push(article);
    }
}

/// The team that a storyline is about, which can be the one of its player.
fn team_of(
    storyline: &Storyline<NewsFact>,
    player: Option<&PlayerId>,
    (result, scoop): (&Won<'_>, &MatchScoop<'_>),
) -> TeamId {
    let party = player.and_then(|player| scoop.party_of(player));
    match party.unwrap_or_else(|| storyline.party()) {
        Party::Winner => result.winner.clone(),
        Party::Loser => result.loser.clone(),
    }
}
