// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The sentences and paragraphs that articles are made of.

use crate::{Id, Keyed, Kind, Locale};

use super::{Gap, PortalId, StorylineId, Template};

/// Marks the id of an excerpt.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ExcerptKind {}

impl Kind for ExcerptKind {
    const NAME: &'static str = "excerpt";
}

/// Names an excerpt, such as `excerpt:menos_result_3`.
pub type ExcerptId = Id<ExcerptKind>;

/// Where an excerpt goes in an article.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Place {
    /// The biggest words.
    Title,
    /// What comes under the title in a list.
    Summary,
    /// The first paragraph, which says who beat whom.
    Result,
    /// One of the other paragraphs.
    Detail,
    /// The words before someone of the winning team speaks.
    WinnerSays,
    /// The words before someone of the losing team speaks.
    LoserSays,
    /// The last paragraph, which says what comes next.
    Next,
    /// The biggest words of an article about a player who provokes a rival.
    TauntTitle,
    /// What comes under that title in a list.
    TauntSummary,
    /// The first paragraph of that article, which says who plays against whom.
    Opening,
    /// The words before the one who provokes speaks.
    TalkerSays,
    /// The words before the rival answers.
    TargetSays,
    /// How the two teams did against each other.
    Record,
}

impl Place {
    /// Whether someone speaks after it.
    #[must_use]
    pub const fn introduces(self) -> bool {
        matches!(
            self,
            Self::WinnerSays | Self::LoserSays | Self::TalkerSays | Self::TargetSays
        )
    }

    /// Whether it is in an article about a player who provokes a rival.
    #[must_use]
    pub const fn is_trash_talk(self) -> bool {
        matches!(
            self,
            Self::TauntTitle
                | Self::TauntSummary
                | Self::Opening
                | Self::TalkerSays
                | Self::TargetSays
                | Self::Record
        )
    }

    /// Every one, in order.
    pub const ALL: [Self; 13] = [
        Self::Title,
        Self::Summary,
        Self::Result,
        Self::Detail,
        Self::WinnerSays,
        Self::LoserSays,
        Self::Next,
        Self::TauntTitle,
        Self::TauntSummary,
        Self::Opening,
        Self::TalkerSays,
        Self::TargetSays,
        Self::Record,
    ];

    /// What every article about a match has.
    pub const NEEDED: [Self; 3] = [Self::Title, Self::Summary, Self::Result];

    /// What every article about a player who provokes a rival has.
    pub const NEEDED_FOR_TRASH_TALK: [Self; 4] = [
        Self::TauntTitle,
        Self::TauntSummary,
        Self::Opening,
        Self::TalkerSays,
    ];

    /// The most characters that its text can have.
    #[must_use]
    pub const fn most(self) -> usize {
        match self {
            Self::Title | Self::TauntTitle => 100,
            Self::Summary
            | Self::TauntSummary
            | Self::WinnerSays
            | Self::LoserSays
            | Self::TalkerSays
            | Self::TargetSays => 160,
            Self::Result | Self::Detail | Self::Next | Self::Opening | Self::Record => 500,
        }
    }
}

/// What an excerpt is about.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Subject<F> {
    /// Any match.
    Any,
    /// A storyline.
    Storyline(StorylineId),
    /// A match in which all of these are true.
    Facts(Vec<F>),
}

/// How the team of the portal's region did against one from elsewhere.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum RegionSide {
    /// It won.
    Won,
    /// It lost.
    Lost,
}

/// When an excerpt fits.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rule<F> {
    /// Who writes it.
    pub portal: PortalId,
    /// Where it goes.
    pub place: Place,
    /// What it is about.
    pub subject: Subject<F>,
    /// Facts that it doesn't go with.
    pub unless: Vec<F>,
    /// The only side it is for. Without one, it takes none.
    pub side: Option<RegionSide>,
    /// Whether it is hard on the loser.
    pub is_harsh: bool,
}

/// A piece of an article, in every language that it has.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Excerpt<F> {
    /// When it fits.
    pub rule: Rule<F>,
    /// Its words. The first language comes first.
    pub texts: Keyed<Template, Locale>,
}

impl<F> Rule<F> {
    /// Whether it fits any match at all.
    #[must_use]
    pub const fn is_for_any(&self) -> bool {
        matches!(self.subject, Subject::Any)
            && self.unless.is_empty()
            && self.side.is_none()
            && !self.is_harsh
    }

    /// What its text has to name. The result says who beat whom, and words before a
    /// quote say who speaks.
    #[must_use]
    pub const fn must_name(&self) -> &'static [Gap] {
        match self.place {
            Place::Result => &[Gap::WINNER, Gap::LOSER, Gap::SCORE],
            Place::WinnerSays | Place::LoserSays | Place::TalkerSays | Place::TargetSays => {
                &[Gap::SPEAKER]
            }
            Place::Opening => &[Gap::SPEAKER_TEAM, Gap::TARGET_TEAM],
            Place::Title
            | Place::Summary
            | Place::Detail
            | Place::Next
            | Place::TauntTitle
            | Place::TauntSummary
            | Place::Record => &[],
        }
    }
}

/// The language for an article that someone wants to read in this one. All of its
/// texts need to have it. Otherwise that is English, or else the first one that
/// they share.
#[must_use]
pub fn shared_language<'a>(texts: &[Vec<&'a Locale>], wanted: &'a Locale) -> Option<&'a Locale> {
    let (first, others) = texts.split_first()?;
    let shared = || {
        let first = first.iter().copied();
        first.filter(|language| others.iter().all(|text| text.contains(language)))
    };
    shared()
        .find(|language| *language == wanted)
        .or_else(|| shared().find(|language| **language == Locale::english()))
        .or_else(|| shared().next())
}

#[cfg(test)]
mod tests {
    use super::{Place, RegionSide, Rule, Subject, shared_language};
    use crate::{Gap, Locale, TeamFact};

    fn rule(place: Place) -> Rule<TeamFact> {
        Rule {
            portal: "portal:menos".parse().unwrap(),
            place,
            subject: Subject::Any,
            unless: Vec::new(),
            side: None,
            is_harsh: false,
        }
    }

    #[test]
    fn someone_speaks_after_two_of_the_places() {
        let speaks = Place::ALL.map(Place::introduces);
        let of_match = [false, false, false, false, true, true, false];
        let before = [false, false, false, true, true, false];
        assert_eq!(speaks[..7], of_match);
        assert_eq!(speaks[7..], before);
        let is_trash_talk = Place::ALL.map(Place::is_trash_talk);
        assert_eq!(is_trash_talk, std::array::from_fn(|place| place >= 7));
    }

    #[test]
    fn a_rule_says_if_it_fits_any_match() {
        let any = rule(Place::Title);
        assert!(any.is_for_any());
        let others = [
            Rule {
                subject: Subject::Facts(vec![TeamFact::Upset]),
                ..any.clone()
            },
            Rule {
                unless: vec![TeamFact::Upset],
                ..any.clone()
            },
            Rule {
                side: Some(RegionSide::Won),
                ..any.clone()
            },
            Rule {
                is_harsh: true,
                ..any
            },
        ];
        assert!(others.iter().all(|one| !one.is_for_any()));
    }

    // spec: PKGE-035
    #[test]
    fn some_parts_have_to_name_someone() {
        let must = Place::ALL.map(|place| rule(place).must_name().len());
        assert_eq!(must, [0, 0, 3, 0, 1, 1, 0, 0, 0, 2, 1, 1, 0]);
        let result = rule(Place::Result);
        assert_eq!(result.must_name(), [Gap::WINNER, Gap::LOSER, Gap::SCORE]);
        assert!(Place::ALL.is_sorted());
        assert_eq!(
            Place::ALL.map(Place::most),
            [
                100, 160, 500, 500, 160, 160, 500, 100, 160, 500, 160, 160, 500
            ]
        );
    }

    // spec: NEWS-016
    #[test]
    fn an_article_is_in_a_language_that_all_of_it_has() {
        let shown = |texts: &[&[&str]], wanted: &str| {
            let locale = |code: &&str| Locale::new(code).unwrap();
            let texts: Vec<Vec<Locale>> = texts
                .iter()
                .map(|codes| codes.iter().map(locale).collect())
                .collect();
            let texts: Vec<Vec<&Locale>> = texts.iter().map(|one| one.iter().collect()).collect();
            let wanted = Locale::new(wanted).unwrap();
            shared_language(&texts, &wanted).map(ToString::to_string)
        };
        let both: &[&str] = &["ko", "en", "pt-BR"];
        assert_eq!(shown(&[both, both], "pt-BR").unwrap(), "pt-BR");
        assert_eq!(shown(&[both, &["en"]], "pt-BR").unwrap(), "en");
        assert_eq!(shown(&[both, &["pt-BR", "ko"]], "en").unwrap(), "ko");
        assert_eq!(shown(&[&["en"], &["ko"]], "en"), None);
        assert_eq!(shown(&[], "en"), None);
    }
}
