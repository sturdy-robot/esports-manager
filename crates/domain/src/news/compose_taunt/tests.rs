// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::BTreeMap;

use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::SeedableRng;

use super::{Exchange, TauntDraft, compose_taunt};
use crate::{
    Available, AvailableQuote, Count, Description, ExcerptId, Gap, History, Meeting, Moment, Place,
    PlayerId, QuoteId, QuoteRule, Rule, Subject, Taunt, TauntFact, Voice, Words,
};

/// Two players, and what is going on between them.
struct Two {
    taunt: Taunt,
    talker: PlayerId,
    rival: PlayerId,
    answers: bool,
    natures: Vec<Description>,
    unknown: Option<Gap>,
}

impl Exchange<TauntFact> for Two {
    fn moment(&self) -> Moment {
        self.taunt.moment
    }

    fn holds(&self, fact: &TauntFact) -> bool {
        self.taunt.has(*fact)
    }

    fn knows(&self, gap: Gap, _: &[TauntFact]) -> bool {
        self.unknown != Some(gap)
    }

    fn rank(&self, fact: &TauntFact) -> u8 {
        fact.rank()
    }

    fn talker(&self) -> &PlayerId {
        &self.talker
    }

    fn answers(&self) -> Option<&PlayerId> {
        self.answers.then_some(&self.rival)
    }

    fn is(&self, player: &PlayerId, nature: Description) -> bool {
        *player == self.talker && self.natures.contains(&nature)
    }
}

/// After these matches between their teams, from the newest. A final that the
/// talker's team won is `f`, another win is `w`, and a defeat is `l`.
fn two(matches: &str) -> Two {
    let meetings = matches.chars().map(|one| Meeting {
        has_won: one != 'l',
        is_final: one == 'f',
    });
    Two {
        taunt: Taunt {
            history: History::new(&meetings.collect::<Vec<_>>()),
            ..Taunt::default()
        },
        talker: "player:kuaze".parse().unwrap(),
        rival: "player:namoro".parse().unwrap(),
        answers: false,
        natures: Vec::new(),
        unknown: None,
    }
}

#[derive(Default)]
struct World {
    excerpts: BTreeMap<ExcerptId, Available<TauntFact>>,
    quotes: BTreeMap<QuoteId, AvailableQuote<TauntFact>>,
}

fn run() -> TauntFact {
    TauntFact::TalkerWon(Count::new(3).unwrap())
}

impl World {
    /// One excerpt for each place, for two portals.
    fn new() -> Self {
        let mut world = Self::default();
        for portal in ["bode", "frenemy"] {
            world.part(portal, "title", Place::TauntTitle, &[]);
            world.part(portal, "summary", Place::TauntSummary, &[]);
            world.part(portal, "opening", Place::Opening, &[]);
            world.part(portal, "says", Place::TalkerSays, &[]);
            world.part(portal, "answers", Place::TargetSays, &[]);
            world.part(portal, "run", Place::Record, &[run()]);
            world.part(portal, "last", Place::Record, &[TauntFact::TalkerWonLast]);
        }
        world
    }

    fn part(&mut self, portal: &str, name: &str, place: Place, when: &[TauntFact]) {
        let rule = Rule {
            portal: format!("portal:{portal}").parse().unwrap(),
            place,
            subject: if when.is_empty() {
                Subject::Any
            } else {
                Subject::Facts(when.to_vec())
            },
            unless: Vec::new(),
            side: None,
            is_harsh: false,
        };
        let one = Available {
            rule,
            gaps: [].into(),
            last_used: None,
        };
        let id = format!("excerpt:{portal}_{name}").parse().unwrap();
        self.excerpts.insert(id, one);
    }

    fn quote(mut self, name: &str, voice: Voice, when: &[TauntFact]) -> Self {
        let rule = QuoteRule {
            voice,
            nature: None,
            when: when.to_vec(),
            unless: Vec::new(),
        };
        let one = AvailableQuote {
            rule,
            gaps: [].into(),
            last_used: None,
        };
        let id = format!("quote:{name}").parse().unwrap();
        self.quotes.insert(id, one);
        self
    }

    fn change(mut self, quote: &str, change: impl Fn(&mut AvailableQuote<TauntFact>)) -> Self {
        let id: QuoteId = format!("quote:{quote}").parse().unwrap();
        self.quotes.get_mut(&id).map(change).unwrap();
        self
    }

    fn compose(&self, two: &Two, seed: u64) -> Option<TauntDraft> {
        let words = Words {
            excerpts: &self.excerpts,
            quotes: &self.quotes,
        };
        compose_taunt(words, two, &mut ChaCha8Rng::seed_from_u64(seed))
    }

    /// The paragraphs of many articles, without the portal, in a short form.
    fn bodies(&self, two: &Two) -> Vec<String> {
        let all = (0..40).filter_map(|seed| self.compose(two, seed));
        let mut bodies: Vec<String> = all.map(|draft| body(&draft)).collect();
        bodies.sort_unstable();
        bodies.dedup();
        bodies
    }
}

fn body(draft: &TauntDraft) -> String {
    let parts = draft.passages.iter().skip(3).map(|one| {
        let excerpt = one.excerpt.to_string();
        let (_, name) = excerpt.rsplit_once('_').unwrap();
        let said = one.said.as_ref();
        let said = said.map(|said| format!("={} {}", said.quote, said.speaker));
        format!("{name}{}", said.unwrap_or_default())
    });
    let text = parts.collect::<Vec<_>>().join(", ");
    text.replace("quote:", "").replace("player:", "")
}

#[test]
fn an_article_says_who_plays_and_what_the_talker_said() {
    let world = World::new().quote("calm", Voice::Talker, &[]);
    let draft = world.compose(&two(""), 1).unwrap();
    let names = draft.passages.iter().map(|one| one.excerpt.to_string());
    let portal = draft.portal.to_string().replace("portal:", "excerpt:");
    let expected = ["title", "summary", "opening", "says"].map(|name| format!("{portal}_{name}"));
    assert_eq!(names.collect::<Vec<_>>(), expected);
    assert_eq!(body(&draft), "says=calm kuaze");
}

#[test]
fn portals_take_turns() {
    let mut world = World::new().quote("calm", Voice::Talker, &[]);
    let portals = |world: &World| {
        let all = (0..20).filter_map(|seed| world.compose(&two(""), seed));
        let mut all: Vec<String> = all.map(|draft| draft.portal.to_string()).collect();
        all.sort_unstable();
        all.dedup();
        all
    };
    assert_eq!(portals(&world), ["portal:bode", "portal:frenemy"]);
    let id: ExcerptId = "excerpt:bode_title".parse().unwrap();
    world.excerpts.get_mut(&id).unwrap().last_used = Some(3);
    assert_eq!(portals(&world), ["portal:frenemy"]);
    // One that can't write about this leaves it to the other.
    let frenemy: ExcerptId = "excerpt:frenemy_opening".parse().unwrap();
    world.excerpts.remove(&frenemy);
    assert_eq!(portals(&world), ["portal:bode"]);
}

// spec: PRES-010
#[test]
fn either_the_talker_or_the_portal_counts_the_wins() {
    let world =
        World::new()
            .quote("easy", Voice::Talker, &[])
            .quote("three", Voice::Talker, &[run()]);
    let always = two("www");
    assert_eq!(
        world.bodies(&always),
        ["run, says=easy kuaze", "says=three kuaze"]
    );
    // Without words for one of the two, it is always the other.
    let alone = World::new().quote("easy", Voice::Talker, &[]);
    assert_eq!(alone.bodies(&always), ["run, says=easy kuaze"]);
    let alone = World::new().quote("three", Voice::Talker, &[run()]);
    assert_eq!(alone.bodies(&always), ["says=three kuaze"]);
    // The last match alone comes after the quote.
    assert_eq!(world.bodies(&two("wl")), ["says=easy kuaze, last"]);
    assert_eq!(world.bodies(&two("lww")), ["says=easy kuaze"]);
}

#[test]
fn the_rival_answers_at_the_end() {
    let world = World::new()
        .quote("easy", Voice::Talker, &[])
        .quote("three", Voice::Talker, &[run()])
        .quote("wait", Voice::Target, &[])
        .quote("true", Voice::Target, &[run()]);
    let answered = Two {
        answers: true,
        ..two("www")
    };
    // Nobody admits what the other one didn't say.
    assert_eq!(
        world.bodies(&answered),
        [
            "run, says=easy kuaze, answers=wait namoro",
            "says=three kuaze, answers=true namoro",
            "says=three kuaze, answers=wait namoro",
        ]
    );
    // Without words for it, there is no answer.
    let silent = World::new().quote("easy", Voice::Talker, &[]);
    let answered = Two {
        answers: true,
        ..two("")
    };
    assert_eq!(silent.bodies(&answered), ["says=easy kuaze"]);
}

#[test]
fn a_quote_has_to_suit_the_talker_and_the_moment() {
    let world = World::new()
        .quote("any", Voice::Talker, &[])
        .quote("proud", Voice::Talker, &[])
        .change("proud", |one| {
            one.rule.nature = Some(Description::Proud);
        });
    assert_eq!(world.bodies(&two("")), ["says=any kuaze"]);
    let proud = Two {
        natures: vec![Description::Proud],
        ..two("")
    };
    assert_eq!(world.bodies(&proud), ["says=any kuaze", "says=proud kuaze"]);
    let used = world.change("any", |one| one.last_used = Some(1));
    assert_eq!(used.bodies(&proud), ["says=proud kuaze"]);
    let not_now = used.change("proud", |one| {
        one.rule.unless = vec![TauntFact::AboutPlayer];
    });
    assert_eq!(not_now.bodies(&proud), ["says=any kuaze"]);
    let unknown = Two {
        unknown: Some(Gap::LAST_SCORE),
        ..two("")
    };
    let score = not_now.change("any", |one| one.gaps = [Gap::LAST_SCORE].into());
    assert_eq!(score.bodies(&unknown), [""; 0]);
    assert_eq!(score.bodies(&two("")), ["says=any kuaze"]);
}

// spec: PRES-022
#[test]
fn a_text_from_before_a_match_never_comes_after_one() {
    let won = TauntFact::JustWon;
    let mut world = World::new()
        .quote("easy", Voice::Talker, &[])
        .quote("again", Voice::Talker, &[won])
        .quote("wait", Voice::Target, &[])
        .quote("fine", Voice::Target, &[won]);
    let after = Two {
        taunt: Taunt {
            moment: Moment::AfterWin,
            ..two("www").taunt
        },
        answers: true,
        ..two("")
    };
    // Every paragraph that the portals have is for another moment.
    assert_eq!(world.bodies(&after), [""; 0]);
    for (name, place) in [
        ("wontitle", Place::TauntTitle),
        ("wonsummary", Place::TauntSummary),
        ("wonopening", Place::Opening),
        ("wonsays", Place::TalkerSays),
        ("wonanswers", Place::TargetSays),
    ] {
        world.part("bode", name, place, &[won]);
    }
    assert_eq!(
        world.bodies(&after),
        ["wonsays=again kuaze, wonanswers=fine namoro"]
    );
    world.part("bode", "wonrun", Place::Record, &[won, run()]);
    assert_eq!(
        world.bodies(&after),
        ["wonrun, wonsays=again kuaze, wonanswers=fine namoro"]
    );
    // And the other way round.
    assert_eq!(world.bodies(&two("")), ["says=easy kuaze"],);
}

#[test]
fn what_matters_most_comes_first() {
    let finals = TauntFact::TalkerWonFinals(Count::new(2).unwrap());
    let mut world = World::new()
        .quote("final", Voice::Talker, &[TauntFact::BeforeFinal])
        .quote("easy", Voice::Talker, &[TauntFact::AboutPlayer]);
    for portal in ["bode", "frenemy"] {
        world.part(portal, "finals", Place::Record, &[finals]);
    }
    let mut winner = two("fff");
    winner.taunt.is_final = true;
    assert_eq!(world.bodies(&winner), ["finals, says=final kuaze"]);
}
