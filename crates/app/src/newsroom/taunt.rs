// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Writes about a player who provokes a rival.

use std::collections::{BTreeMap, BTreeSet};

use domain::{
    Date, Description, Exchange, Gap, Moment, NewsKind, Passage, PlayerId, QuoteId, Subject,
    TauntDraft, compose_taunt,
};
use rand::{Rng, RngExt};
use rand_chacha::ChaCha8Rng;

use super::desk::Desk;
use super::filler::named;
use super::scoop::{number, roles};
use super::{Article, ArticleContent, NewsChoices, TauntArticle, UsedExcerpt, UsedQuote, Value};
use crate::news_fact::NewsFact;
use crate::taunts::Provocation;
use crate::{BrokenSave, Save};

/// Writes about it, if a portal that the user reads has words for it.
pub(crate) fn about_taunt(
    save: &mut dyn Save,
    today: Date,
    provocation: &Provocation,
    random: ChaCha8Rng,
) -> Result<Option<Article>, BrokenSave> {
    let scoop = TauntScoop::gather(save, provocation)?;
    let mut desk = Desk::open(save, today, random)?;
    desk.write_taunt(&scoop);
    Ok(desk.articles.pop())
}

/// A provocation, from the side of those who write about it.
struct TauntScoop<'a> {
    provocation: &'a Provocation,
    /// The talker and the rival: who they are, their team and their role.
    sides: [Side; 2],
    natures: [Vec<Description>; 2],
}

/// One of the two players.
struct Side {
    /// What a gap about them stands for, by the end of its name.
    values: [(&'static str, Option<Value>); 3],
}

impl<'a> TauntScoop<'a> {
    fn gather(save: &mut dyn Save, provocation: &'a Provocation) -> Result<Self, BrokenSave> {
        let about = &provocation.about;
        let mut side = |(player, team): &'a (PlayerId, domain::TeamId)| {
            let mut roles = roles(save, team)?.into_iter();
            let role = roles.find(|(id, _)| id == player).map(|(_, role)| role);
            Ok::<_, BrokenSave>(Side {
                values: [
                    ("", Some(Value::Player(player.clone()))),
                    ("_role", role),
                    ("_team", Some(Value::Team(team.clone()))),
                ],
            })
        };
        Ok(Self {
            sides: [side(&about.talker)?, side(&about.rival)?],
            natures: [0, 1].map(|one: usize| {
                let personality = provocation.personalities.get(one);
                personality.map_or_else(Vec::new, domain::Personality::descriptions)
            }),
            provocation,
        })
    }

    /// What a gap stands for. In an answer, the rival is the one who speaks.
    fn value(&self, gap: Gap, facts: &[NewsFact], is_answer: bool) -> Option<Value> {
        let name = gap.as_str();
        let [talker, rival] = &self.sides;
        let (speaker, target) = if is_answer {
            (rival, talker)
        } else {
            (talker, rival)
        };
        for (start, side) in [("speaker", speaker), ("target", target)] {
            if let Some(end) = name.strip_prefix(start) {
                let mut values = side.values.iter();
                return values.find(|(own, _)| *own == end)?.1.clone();
            }
        }
        if gap == Gap::WEEKDAY {
            return Some(Value::Weekday(self.provocation.day.weekday()));
        }
        // After a win, the last match is the one that is just over.
        if [Gap::LAST_SCORE, Gap::SCORE].contains(&gap) {
            let (won, lost) = self.provocation.last_score?;
            return Some(Value::Text(format!("{won}\u{2013}{lost}")));
        }
        let streak = facts.iter().find_map(|fact| match fact {
            NewsFact::Taunt(fact) => self.provocation.taunt.streak(*fact),
            NewsFact::Team(_) | NewsFact::Player(_) | NewsFact::Moba(_) => None,
        });
        let streak = streak.filter(|_| gap == Gap::STREAK);
        streak.map(|streak| Value::Number(number(streak)))
    }

    fn natures_of(&self, player: &PlayerId) -> &[Description] {
        let [talker, rival] = &self.natures;
        if *player == self.provocation.about.talker.0 {
            talker
        } else {
            rival
        }
    }
}

impl Exchange<NewsFact> for TauntScoop<'_> {
    fn moment(&self) -> Moment {
        self.provocation.about.moment
    }

    fn holds(&self, fact: &NewsFact) -> bool {
        match fact {
            NewsFact::Taunt(fact) => self.provocation.taunt.has(*fact),
            NewsFact::Team(_) | NewsFact::Player(_) | NewsFact::Moba(_) => false,
        }
    }

    fn knows(&self, gap: Gap, facts: &[NewsFact]) -> bool {
        is_in_article(gap) || gap == Gap::SAID || self.value(gap, facts, false).is_some()
    }

    fn rank(&self, fact: &NewsFact) -> u8 {
        match fact {
            NewsFact::Taunt(fact) => fact.rank(),
            NewsFact::Team(_) | NewsFact::Player(_) | NewsFact::Moba(_) => u8::MAX,
        }
    }

    fn talker(&self) -> &PlayerId {
        &self.provocation.about.talker.0
    }

    fn answers(&self) -> Option<&PlayerId> {
        let rival = &self.provocation.about.rival.0;
        self.provocation.does_answer.then_some(rival)
    }

    fn is(&self, player: &PlayerId, nature: Description) -> bool {
        self.natures_of(player).contains(&nature)
    }
}

/// Whether the article itself has what this gap stands for.
fn is_in_article(gap: Gap) -> bool {
    gap == Gap::LEAGUE
}

impl Desk {
    fn write_taunt(&mut self, scoop: &TauntScoop<'_>) {
        let words = self.choices.words();
        let Some(TauntDraft { portal, passages }) = compose_taunt(words, scoop, &mut self.random)
        else {
            return;
        };
        let taunt = passages.iter().find_map(|one| one.said.as_ref());
        let Some(taunt) = taunt.map(|said| said.quote.clone()) else {
            return;
        };
        let choices = &self.choices;
        let random = &mut self.random;
        let passages = passages.into_iter();
        let excerpts = passages.filter_map(|one| fill(choices, scoop, &taunt, one, random));
        let content = ArticleContent::Taunt(TauntArticle {
            excerpts: excerpts.collect(),
            about: scoop.provocation.about.clone(),
        });
        self.print(portal, content, NewsKind::Interviews, &[]);
    }
}

/// Writes down what each gap of a passage stands for.
fn fill(
    choices: &NewsChoices,
    scoop: &TauntScoop<'_>,
    taunt: &QuoteId,
    Passage { excerpt, said, .. }: Passage,
    random: &mut impl Rng,
) -> Option<UsedExcerpt> {
    let one = choices.excerpts.get(&excerpt)?;
    let speaker = said.as_ref().map(|said| &said.speaker);
    let is_answer = speaker.is_some_and(|speaker| speaker != scoop.talker());
    let mut values = BTreeMap::new();
    let mut add = |gaps: &BTreeSet<Gap>, facts: &[NewsFact]| {
        let own = gaps.iter().filter(|gap| !is_in_article(**gap));
        values.extend(own.filter_map(|gap| {
            let value = if *gap == Gap::SAID {
                Value::Said(taunt.clone())
            } else {
                scoop.value(*gap, facts, is_answer)?
            };
            Some(named(*gap, value))
        }));
        // The words around a role follow its player.
        for (role, of) in [
            (Gap::SPEAKER_ROLE, Gap::SPEAKER),
            (Gap::TARGET_ROLE, Gap::TARGET),
        ] {
            if gaps.contains(&role) {
                values.extend(
                    scoop
                        .value(of, facts, is_answer)
                        .map(|value| named(of, value)),
                );
            }
        }
    };
    let facts = match &one.rule.subject {
        Subject::Facts(facts) => facts.as_slice(),
        Subject::Any | Subject::Storyline(_) => &[],
    };
    add(&one.gaps, facts);
    let said = said.and_then(|said| {
        let quote = choices.quotes.get(&said.quote)?;
        add(&quote.gaps, &quote.rule.when);
        Some(UsedQuote {
            id: said.quote,
            pick: random.random(),
        })
    });
    Some(UsedExcerpt {
        id: excerpt,
        pick: random.random(),
        values,
        said,
    })
}
