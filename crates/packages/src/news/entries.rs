// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The news of a world that may still have problems.

use std::collections::BTreeMap;

use app::{BadNews, News, NewsFact, Problem, Reason, Svg};
use domain::{
    Excerpt, ExcerptKind, Gap, Moment, NewsKind, Place, Portal, PortalId, PortalKind, Quote,
    QuoteKind, Rule, Scene, SceneKind, Story, StoryKind, Storyline, StorylineKind, Subject,
    TauntFact, shared_language,
};

use super::{excerpt, quote};
use crate::picture::Pictures;
use crate::piece::Piece;
use crate::raw;
use crate::reader::{Entries, Entry, Reader, values};

/// The lists of the news in one file.
pub(crate) struct Lists<'a> {
    pub(crate) portals: raw::Things<'a>,
    pub(crate) scenes: raw::Things<'a>,
    pub(crate) storylines: raw::Things<'a>,
    pub(crate) excerpts: raw::Things<'a>,
    pub(crate) quotes: raw::Things<'a>,
    pub(crate) stories: raw::Things<'a>,
}

/// Every part of the news so far.
#[derive(Default)]
pub(crate) struct NewsEntries<'a> {
    portals: Entries<'a, PortalKind, (Portal, Option<Svg>)>,
    scenes: Entries<'a, SceneKind, (Scene<NewsFact>, Option<Svg>)>,
    storylines: Entries<'a, StorylineKind, Storyline<NewsFact>>,
    excerpts: Entries<'a, ExcerptKind, Excerpt<NewsFact>>,
    quotes: Entries<'a, QuoteKind, Quote<NewsFact>>,
    stories: Entries<'a, StoryKind, Story>,
}

/// An id that a field of a thing mentions.
pub(crate) type Mention<'a> = (Piece<'a>, &'static str, String);

impl<'a> NewsEntries<'a> {
    pub(crate) fn add(
        &mut self,
        lists: Lists<'a>,
        reader: &mut Reader<'a, '_>,
        pictures: &Pictures,
    ) {
        reader.add(lists.portals, &mut self.portals, |portal| {
            super::portal(portal, pictures)
        });
        reader.add(lists.scenes, &mut self.scenes, |scene| {
            super::scene(scene, pictures)
        });
        reader.add(lists.storylines, &mut self.storylines, excerpt::storyline);
        reader.add_parts(lists.excerpts, &mut self.excerpts, excerpt::excerpt);
        reader.add_parts(lists.quotes, &mut self.quotes, quote::quote);
        reader.add_parts(lists.stories, &mut self.stories, super::story);
    }

    /// Every id of another thing that the news needs.
    pub(crate) fn mentions(&self) -> Vec<Mention<'a>> {
        let portals = self.portals.values().filter_map(|Entry { value, piece }| {
            let region = value.0.region.as_ref()?;
            Some((*piece, "region", region.to_string()))
        });
        let storylines = self.storylines.values().flat_map(|Entry { value, piece }| {
            let before = value.before().iter();
            before.map(|other| (*piece, "before", other.to_string()))
        });
        let excerpts = self.excerpts.values().flat_map(|Entry { value, piece }| {
            let portal = (*piece, "portal", value.rule.portal.to_string());
            let storyline = if let Subject::Storyline(storyline) = &value.rule.subject {
                Some((*piece, "storyline", storyline.to_string()))
            } else {
                None
            };
            storyline.into_iter().chain([portal])
        });
        let stories = self.stories.values();
        let stories =
            stories.map(|Entry { value, piece }| (*piece, "portal", value.portal.to_string()));
        let all = portals.chain(storylines).chain(excerpts).chain(stories);
        all.collect()
    }

    /// Everything that doesn't go together.
    pub(crate) fn check(&self) -> Vec<Problem> {
        let excerpts = self.excerpts.values();
        let excerpts =
            excerpts.map(|Entry { value, piece }| (&value.rule.portal, kind_of(value), *piece));
        let stories = self.stories.values();
        let stories =
            stories.map(|Entry { value, piece }| (&value.portal, NewsKind::Satire, *piece));
        let mut problems: Vec<Problem> = excerpts
            .chain(stories)
            .flat_map(|(portal, kind, piece)| self.other_portal(portal, kind, piece))
            .collect();
        for Entry { value, piece } in self.excerpts.values() {
            if let Subject::Storyline(of) = &value.rule.subject
                && let Some(storyline) = self.storylines.get(of)
            {
                problems.extend(excerpt::check_gaps(value, &storyline.value, *piece));
            }
        }
        problems
    }

    /// Reports something that its portal wouldn't write.
    fn other_portal(&self, id: &PortalId, kind: NewsKind, piece: Piece<'_>) -> Vec<Problem> {
        let Some(portal) = self.portals.get(id) else {
            return Vec::new();
        };
        let writes = &portal.value.0.writes;
        if writes.contains(&kind) {
            return Vec::new();
        }
        let reason = Reason::News(BadNews::OtherPortal {
            portal: id.to_string(),
            kind: format!("{kind:?}"),
            writes: writes.iter().map(|kind| format!("{kind:?}")).collect(),
        });
        piece.mentions(Some("portal"), &id.to_string(), &reason)
    }

    /// Reports the portals that couldn't write about some match. A problem with an
    /// excerpt can hide another one, so this only makes sense without any.
    pub(crate) fn check_portals(&self) -> Vec<Problem> {
        let mut excerpts: BTreeMap<&PortalId, Vec<&Excerpt<NewsFact>>> = BTreeMap::new();
        for Entry { value, .. } in self.excerpts.values() {
            excerpts.entry(&value.rule.portal).or_default().push(value);
        }
        let mut problems = Vec::new();
        for (id, own) in excerpts {
            let Some(Entry { piece, .. }) = self.portals.get(id) else {
                continue;
            };
            let missing = Written::ALL
                .into_iter()
                .flat_map(|one| one.missing(id, &own));
            problems.extend(missing.map(|problem| piece.problem(Reason::News(problem))));
            let languages: Vec<_> = own.iter().map(|one| excerpt::languages(one)).collect();
            if shared_language(&languages, &domain::Locale::english()).is_none() {
                let reason = BadNews::NoSharedLanguage(id.to_string());
                problems.push(piece.problem(Reason::News(reason)));
            }
        }
        problems
    }

    /// Puts the parts of the news together.
    pub(crate) fn finish(self) -> News {
        let mut news = News {
            storylines: values(self.storylines),
            excerpts: values(self.excerpts),
            quotes: values(self.quotes),
            stories: values(self.stories),
            ..News::default()
        };
        for (id, (portal, logo)) in values(self.portals) {
            news.portal_logos
                .extend(logo.map(|logo| (id.clone(), logo)));
            news.portals.insert(id, portal);
        }
        for (id, (scene, drawing)) in values(self.scenes) {
            // Without a drawing there is always a problem, and no world.
            news.scenes
                .extend(drawing.map(|drawing| (id, (scene, drawing))));
        }
        news
    }
}

/// What an article is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Written {
    Result,
    TrashTalk(Moment),
}

impl Written {
    const ALL: [Self; 3] = [
        Self::Result,
        Self::TrashTalk(Moment::BeforeMatch),
        Self::TrashTalk(Moment::AfterWin),
    ];

    fn of(rule: &Rule<NewsFact>) -> Self {
        if !rule.place.is_trash_talk() {
            return Self::Result;
        }
        Self::TrashTalk(match &rule.subject {
            Subject::Facts(facts) => Moment::of(facts),
            Subject::Any | Subject::Storyline(_) => Moment::BeforeMatch,
        })
    }

    /// The parts that each of these articles has.
    const fn needed(self) -> &'static [Place] {
        match self {
            Self::Result => &Place::NEEDED,
            Self::TrashTalk(_) => &Place::NEEDED_FOR_TRASH_TALK,
        }
    }

    /// The parts that a portal couldn't always write, if it has any text for these
    /// articles.
    fn missing(self, portal: &PortalId, own: &[&Excerpt<NewsFact>]) -> Vec<BadNews> {
        let own = own.iter().copied();
        let own: Vec<_> = own.filter(|one| Self::of(&one.rule) == self).collect();
        let needed = self.needed().iter().filter(|_| !own.is_empty());
        let missing = needed.filter(|place| !always_fits(&own, **place));
        missing.map(|place| self.without(portal, *place)).collect()
    }

    /// What is wrong with a portal that has no text which always fits this part.
    fn without(self, portal: &PortalId, part: Place) -> BadNews {
        let (portal, part) = (portal.to_string(), format!("{part:?}"));
        match self {
            Self::Result | Self::TrashTalk(Moment::BeforeMatch) => BadNews::NoPart { portal, part },
            Self::TrashTalk(Moment::AfterWin) => BadNews::NoPartAfterWin { portal, part },
        }
    }
}

/// Whether one of these fits this place in every article. In trash talk, one about
/// a player and one about a team are enough.
fn always_fits(own: &[&Excerpt<NewsFact>], place: Place) -> bool {
    let own = || own.iter().filter(|one| one.rule.place == place);
    let is_only_about = |fact: TauntFact| {
        own()
            .any(|one| besides_win(&one.rule).is_some_and(|facts| facts == [NewsFact::Taunt(fact)]))
    };
    own().any(|one| is_for_every_match(one))
        || (is_only_about(TauntFact::AboutPlayer) && is_only_about(TauntFact::AboutTeam))
}

/// Whether an excerpt fits every match. The table or the calendar doesn't have its
/// gaps for each of them.
fn is_for_every_match(excerpt: &Excerpt<NewsFact>) -> bool {
    let mut gaps = excerpt.texts.iter().flat_map(|(_, text)| text.gaps());
    besides_win(&excerpt.rule).is_some_and(|facts| facts.is_empty())
        && (excerpt.rule.place.is_trash_talk() || gaps.all(|gap| Gap::IN_ARTICLE.contains(&gap)))
}

/// The facts that an excerpt needs, besides the win that it comes after. Nothing
/// means that something else can keep it out.
fn besides_win(rule: &Rule<NewsFact>) -> Option<Vec<NewsFact>> {
    let Rule {
        subject,
        unless,
        side,
        is_harsh,
        ..
    } = rule;
    let facts = match subject {
        Subject::Any => &[],
        Subject::Facts(facts) => facts.as_slice(),
        Subject::Storyline(_) => return None,
    };
    let is_free = unless.is_empty() && side.is_none() && !is_harsh;
    let won = NewsFact::Taunt(TauntFact::JustWon);
    let facts = facts.iter().copied().filter(|fact| *fact != won);
    is_free.then(|| facts.collect())
}

/// What kind of news an excerpt is for.
const fn kind_of(excerpt: &Excerpt<NewsFact>) -> NewsKind {
    if excerpt.rule.place.is_trash_talk() {
        NewsKind::Interviews
    } else {
        NewsKind::Results
    }
}
