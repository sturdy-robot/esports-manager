// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use app::{
    BadNews, BadPicture, BadStage, Grammar, Key, Origin, Problem, Reason, Rule, Side, SplitPart,
    ValueType,
};

use super::{bad, reason};
use crate::{Language, Texts};

const RULES: [Rule; 30] = [
    Rule::Name { most: 40 },
    Rule::About { most: 160 },
    Rule::Headline { most: 100 },
    Rule::Paragraph { most: 500 },
    Rule::Locale,
    Rule::Colour,
    Rule::PortalId,
    Rule::SceneId,
    Rule::StoryId,
    Rule::StorylineId,
    Rule::ExcerptId,
    Rule::QuoteId,
    Rule::Amount,
    Rule::Tag,
    Rule::Skill { least: 1, most: 99 },
    Rule::Count { least: 1, most: 64 },
    Rule::BestOf { most: 7 },
    Rule::TournamentId,
    Rule::Key,
    Rule::Date,
    Rule::StartDates,
    Rule::Country,
    Rule::Language,
    Rule::RegionId,
    Rule::BackgroundId,
    Rule::TeamId,
    Rule::RoleId,
    Rule::PackageId,
    Rule::PlayerId,
    Rule::Version,
];

/// Every reason. A new one belongs here too, so that both languages show it.
fn bad_pictures() -> [BadPicture; 7] {
    [
        BadPicture::NotAScene("y".to_owned()),
        BadPicture::Missing("a".to_owned()),
        BadPicture::Unknown,
        BadPicture::LogoNotSvg("a".to_owned()),
        BadPicture::NotSquare {
            width: 300,
            height: 200,
        },
        BadPicture::Large {
            side: 2000,
            most: 512,
        },
        BadPicture::Heavy { most: 100 },
    ]
}

fn bad_stages() -> [BadStage; 15] {
    let key = Key::new("x").unwrap();
    let of = Origin::Stage(key.clone());
    let part = SplitPart {
        tournament: "tournament:x".parse().unwrap(),
        split: key.clone(),
        stage: None,
    };
    let side = Side::Winner(key.clone());
    [
        BadStage::TeamCount { found: 1, most: 64 },
        BadStage::NoSuchStage(key.clone()),
        BadStage::NoSuchPlaces {
            of: of.clone(),
            most: 8,
        },
        BadStage::Room { room: 4, found: 3 },
        BadStage::NoSuchSplit(part.clone()),
        BadStage::Backwards(part.clone()),
        BadStage::Circle(part.clone()),
        BadStage::SameTeam(Box::new([of.clone(), part.into()])),
        BadStage::PlaceTwice {
            of: of.clone(),
            place: 3,
        },
        BadStage::StartsOnFreeDay,
        BadStage::TooEarly {
            of,
            ends: "2027-02-06".parse().unwrap(),
        },
        BadStage::NoSuchSide(side.clone()),
        BadStage::SideTwice(side.clone()),
        BadStage::SideUnused(side),
        BadStage::MatchTooEarly(key),
    ]
}

fn outside_season() -> Reason {
    let [first, last] = ["2027-01-04", "2028-01-02"].map(|day| day.parse().unwrap());
    Reason::OutsideSeason { first, last }
}

fn bad_news() -> [BadNews; 13] {
    let text = || "x".to_owned();
    [
        BadNews::OtherPortal {
            portal: text(),
            kind: text(),
            writes: vec![text()],
        },
        BadNews::FactsWithoutMatch,
        BadNews::TwoSubjects,
        BadNews::DetailForAny,
        BadNews::UnknownSpeaker,
        BadNews::OtherMoment(text()),
        BadNews::NotInQuote,
        BadNews::SameFact(text()),
        BadNews::NeverTogether(text(), text()),
        BadNews::MissingNames {
            names: vec![text()],
            language: text(),
        },
        BadNews::NoPart {
            portal: text(),
            part: text(),
        },
        BadNews::NoSharedLanguage(text()),
        BadNews::Paragraphs { most: 5 },
    ]
}

fn reasons() -> Vec<Reason> {
    let text = || "x".to_owned();
    let grammar = [
        Grammar::Comma,
        Grammar::Quote,
        Grammar::ExtraText,
        Grammar::Other,
    ];
    let types = [
        ValueType::Number,
        ValueType::Text,
        ValueType::List,
        ValueType::Map,
        ValueType::Fields,
    ];
    let not_allowed = |rule| Reason::NotAllowed {
        rule,
        found: text(),
    };
    let mut all = vec![
        Reason::Unreadable,
        Reason::NotRon,
        Reason::NoManifest,
        Reason::UnknownFormat(2),
        Reason::RepeatedPackage(text()),
        Reason::MissingPackage(text()),
        Reason::OldPackage {
            id: text(),
            needed: "1.2.0".parse().unwrap(),
            found: "1.0.0".parse().unwrap(),
        },
        Reason::SameId {
            id: text(),
            first: text(),
        },
        Reason::NumberTooFar,
        Reason::UnknownField {
            found: text(),
            known: vec![text()],
        },
        Reason::MissingField(text()),
        Reason::Repeated(text()),
        Reason::UnknownOption {
            found: text(),
            known: vec![text()],
        },
        Reason::NoSuchThing(text()),
        Reason::Empty,
        Reason::BadWeekdays,
        Reason::NoWeights,
        Reason::NoStart,
        Reason::NoBackground,
    ];
    all.extend(bad_stages().map(Reason::Stage));
    all.push(outside_season());
    all.extend(bad_pictures().map(Reason::Picture));
    all.extend(bad_news().map(Reason::News));
    all.extend(grammar.map(Reason::Grammar));
    all.extend(types.map(Reason::WrongType));
    all.extend(RULES.map(not_allowed));
    all
}

#[test]
fn every_reason_has_its_own_text_in_every_language() {
    for language in [Language::En, Language::PtBr] {
        let texts = Texts::load(language).unwrap();
        let mut shown: Vec<String> = reasons()
            .iter()
            .map(|found| reason(&texts, found).unwrap())
            .collect();
        let count = shown.len();
        shown.sort();
        shown.dedup();
        assert_eq!(shown.len(), count, "{language:?}");
    }
}

#[test]
fn the_count_of_problems_is_in_the_right_number() {
    let texts = Texts::load(Language::En).unwrap();
    let problem = Problem {
        file: "a".to_owned(),
        place: None,
        field: None,
        reason: Reason::NotRon,
    };
    let one = bad(&texts, std::slice::from_ref(&problem)).unwrap();
    assert!(one.starts_with("a: The game"), "{one}");
    assert!(one.ends_with("1 problem found."), "{one}");
    let two = bad(&texts, &[problem.clone(), problem]).unwrap();
    assert!(two.ends_with("2 problems found."), "{two}");
}
