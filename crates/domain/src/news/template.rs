// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::fmt;

use crate::Forms;

/// Something that only the game knows, and writes in the middle of a text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Gap {
    name: &'static str,
    has_gender: bool,
}

impl Gap {
    /// The team that won.
    pub const WINNER: Self = Self::name("winner");
    /// The team that lost.
    pub const LOSER: Self = Self::name("loser");
    /// The games that each one won.
    pub const SCORE: Self = Self::plain("score");
    /// The tournament.
    pub const LEAGUE: Self = Self::name("league");
    /// How many matches a run has.
    pub const STREAK: Self = Self::plain("streak");
    /// The player that the facts are about.
    pub const PLAYER: Self = Self::name("player");
    /// The team of that player.
    pub const PLAYER_TEAM: Self = Self::name("player_team");
    /// The role of the player.
    pub const ROLE: Self = Self::plain("role");

    /// Who someone that an article quotes is.
    pub const SPEAKER: Self = Self::name("speaker");
    /// The role of that person.
    pub const SPEAKER_ROLE: Self = Self::plain("speaker_role");
    /// The team of that person.
    pub const SPEAKER_TEAM: Self = Self::name("speaker_team");
    /// The rival that they talk about.
    pub const TARGET: Self = Self::name("target");
    /// The role of the rival.
    pub const TARGET_ROLE: Self = Self::plain("target_role");
    /// The team of the rival.
    pub const TARGET_TEAM: Self = Self::name("target_team");
    /// A few of their words, for a title.
    pub const SAID: Self = Self::plain("said");
    /// The day of the week of the match.
    pub const WEEKDAY: Self = Self::name("weekday");
    /// How the last match between the two teams ended.
    pub const LAST_SCORE: Self = Self::plain("last_score");

    /// What any text about a player who provokes a rival can name.
    pub const OF_TRASH_TALK: [Self; 6] = [
        Self::SPEAKER,
        Self::SPEAKER_ROLE,
        Self::SPEAKER_TEAM,
        Self::TARGET_TEAM,
        Self::LEAGUE,
        Self::WEEKDAY,
    ];

    /// What a text about any match can name, because the article has it.
    pub const IN_ARTICLE: [Self; 4] = [Self::WINNER, Self::LOSER, Self::SCORE, Self::LEAGUE];

    /// What any text about a match can name. The ones from the table and the
    /// calendar aren't there for every match.
    pub const OF_MATCH: [Self; 10] = [
        Self::WINNER,
        Self::LOSER,
        Self::SCORE,
        Self::LEAGUE,
        Self::plain("winner_place"),
        Self::plain("loser_place"),
        Self::plain("winner_record"),
        Self::plain("loser_record"),
        Self::NEXT[0],
        Self::NEXT[1],
    ];

    /// Who each team plays next.
    pub const NEXT: [Self; 2] = [Self::name("winner_next"), Self::name("loser_next")];

    /// A name, such as a team's. The words around it follow its gender.
    #[must_use]
    pub const fn name(name: &'static str) -> Self {
        Self {
            name,
            has_gender: true,
        }
    }

    /// Something without a gender, such as a score.
    #[must_use]
    pub const fn plain(name: &'static str) -> Self {
        Self {
            name,
            has_gender: false,
        }
    }

    /// What texts call it, such as `winner`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        self.name
    }
}

/// As a text has it, such as `{$winner}`.
impl fmt::Display for Gap {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{{${}}}", self.name)
    }
}

/// A piece of a text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Part {
    /// Words to show as they are.
    Text(String),
    /// Something to fill in.
    Gap(Gap),
    /// A word that follows the gender of a name.
    Form(Forms, Gap),
    /// Words that say the same. Each article has one of them.
    OneOf(Vec<String>),
}

/// Chooses between words that say the same. The number belongs to one article,
/// so the article always reads the same.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pick(pub u32);

impl Pick {
    /// The next choice between words.
    pub fn take<'a>(&mut self, words: &'a [String]) -> Option<&'a str> {
        let count = u32::try_from(words.len()).ok()?;
        let place = self.0.checked_rem(count)?;
        self.0 /= count;
        words.get(usize::try_from(place).ok()?).map(String::as_str)
    }
}

/// A text with gaps that the game fills in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Template(Vec<Part>);

impl Template {
    /// Reads a text such as `{$winner} win again`.
    ///
    /// A word that follows the gender of a name has all its forms: before the name,
    /// as in `{o|a $winner}`, or without it, as in `{$winner: cansado|cansada}`.
    /// Words that say the same have a `/` between them, as in `{beat/get past}`.
    ///
    /// # Errors
    ///
    /// Returns the part between braces that isn't one of `allowed`, or the brace
    /// that has no other.
    pub fn new(text: &str, allowed: &[Gap]) -> Result<Self, String> {
        let mut parts = Vec::new();
        let mut rest = text;
        while let Some(start) = rest.find(['{', '}']) {
            let (before, from) = rest.split_at(start);
            if !before.is_empty() {
                parts.push(Part::Text(before.to_owned()));
            }
            // A lone brace is its own mistake.
            let end = from.find('}').map_or(1, |end| end + 1);
            let (written, after) = from.split_at(end);
            let gap = read_gap(written, allowed).ok_or_else(|| written.to_owned())?;
            parts.extend(gap);
            rest = after;
        }
        if !rest.is_empty() {
            parts.push(Part::Text(rest.to_owned()));
        }
        Ok(Self(parts))
    }

    /// Everything that it needs the game to fill in.
    pub fn gaps(&self) -> impl Iterator<Item = Gap> {
        self.0.iter().filter_map(|part| match part {
            Part::Gap(gap) | Part::Form(_, gap) => Some(*gap),
            Part::Text(_) | Part::OneOf(_) => None,
        })
    }

    /// How many characters it has at most. A gap counts as it is written.
    #[must_use]
    pub fn longest(&self) -> usize {
        let count = |text: &str| text.chars().count();
        let parts = self.0.iter().map(|part| match part {
            Part::Text(text) => count(text),
            Part::Gap(gap) => count(&gap.to_string()),
            Part::Form(forms, _) => forms.longest(),
            Part::OneOf(words) => words.iter().map(|one| count(one)).max().unwrap_or(0),
        });
        parts.sum()
    }

    /// Its parts, in order.
    #[must_use]
    pub fn parts(&self) -> &[Part] {
        &self.0
    }
}

/// Reads what is between two braces, with them.
fn read_gap(written: &str, allowed: &[Gap]) -> Option<Vec<Part>> {
    let gap = |text: &str| {
        let name = text.strip_prefix('$')?;
        allowed.iter().copied().find(|gap| gap.name == name)
    };
    let name = |text: &str| gap(text).filter(|gap| gap.has_gender);
    let inside = written.strip_prefix('{')?.strip_suffix('}')?;
    if let Some(gap) = gap(inside) {
        return Some(vec![Part::Gap(gap)]);
    }
    if let Some((of, forms)) = inside.split_once(": ") {
        return Some(vec![Part::Form(Forms::new(forms)?, name(of)?)]);
    }
    if let Some((forms, of)) = inside.rsplit_once(" $") {
        let of = name(&format!("${of}"))?;
        return Some(vec![
            Part::Form(Forms::new(forms)?, of),
            Part::Text(" ".to_owned()),
            Part::Gap(of),
        ]);
    }
    one_of(inside).map(|part| vec![part])
}

/// Reads words that say the same.
fn one_of(inside: &str) -> Option<Part> {
    let words: Vec<String> = inside.split('/').map(str::to_owned).collect();
    let is_plain = !inside.contains(['$', '|']) && words.iter().all(|one| !one.is_empty());
    (words.len() > 1 && is_plain).then_some(Part::OneOf(words))
}

/// In the form that [`Template::new`] reads.
impl fmt::Display for Template {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.iter().try_for_each(|part| match part {
            Part::Text(text) => formatter.write_str(text),
            Part::Gap(gap) => gap.fmt(formatter),
            Part::Form(forms, of) => write!(formatter, "{{${}: {forms}}}", of.name),
            Part::OneOf(words) => write!(formatter, "{{{}}}", words.join("/")),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{Gap, Part, Pick, Template};
    use crate::Forms;

    const WINNER: Gap = Gap::name("winner");
    const LOSER: Gap = Gap::name("loser");
    const SCORE: Gap = Gap::plain("score");
    const ALL: [Gap; 3] = [WINNER, LOSER, SCORE];

    fn words(text: &str) -> Part {
        Part::Text(text.to_owned())
    }

    #[test]
    fn a_text_has_words_and_gaps() {
        let text = "{$winner} beat {$loser}{$score}. Again.";
        let template = Template::new(text, &ALL).unwrap();
        let parts = [
            Part::Gap(WINNER),
            words(" beat "),
            Part::Gap(LOSER),
            Part::Gap(SCORE),
            words(". Again."),
        ];
        assert_eq!(template.parts(), parts);
        assert_eq!(template.to_string(), text);
        assert_eq!(template.gaps().collect::<Vec<_>>(), ALL);
        assert_eq!(ALL.map(Gap::as_str), ["winner", "loser", "score"]);
        let plain = Template::new("No gaps", &[]).unwrap();
        assert_eq!(plain.parts(), [words("No gaps")]);
    }

    // spec: PKGE-032
    #[test]
    fn a_word_can_follow_the_gender_of_a_name() {
        let template = Template::new("{O|A $winner}, {$loser: fora|longe}", &ALL).unwrap();
        let form = |text, of| Part::Form(Forms::new(text).unwrap(), of);
        let parts = [
            form("O|A", WINNER),
            words(" "),
            Part::Gap(WINNER),
            words(", "),
            form("fora|longe", LOSER),
        ];
        assert_eq!(template.parts(), parts);
        assert_eq!(template.gaps().collect::<Vec<_>>(), [WINNER, WINNER, LOSER]);
        // A save keeps the text, and reads the same thing back.
        let again = Template::new(&template.to_string(), &ALL);
        assert_eq!(again.unwrap(), template);
    }

    #[test]
    fn words_that_say_the_same_take_turns() {
        let text = "{$winner} {beat/get past/see off} {$loser} {again/once more}";
        let template = Template::new(text, &ALL).unwrap();
        assert_eq!(template.to_string(), text);
        let read = |number| {
            let mut pick = Pick(number);
            let chosen = template.parts().iter().filter_map(|part| match part {
                Part::OneOf(words) => pick.take(words).map(str::to_owned),
                Part::Text(_) | Part::Gap(_) | Part::Form(..) => None,
            });
            chosen.collect::<Vec<_>>().join(" ")
        };
        let all: std::collections::BTreeSet<String> = (0..6).map(read).collect();
        assert_eq!(all.len(), 6);
        assert_eq!(read(4), "get past once more");
        assert_eq!(read(10), read(4));
        assert_eq!(Pick(3).take(&[]), None);
    }

    #[test]
    fn a_text_is_as_long_as_its_longest_words() {
        let longest = |text| Template::new(text, &ALL).unwrap().longest();
        assert_eq!(longest("Olá!"), 4);
        assert_eq!(longest("{$score}"), 8);
        assert_eq!(longest("{beat/get past} it"), 11);
        assert_eq!(longest("{$winner: só|unida}"), 5);
        assert_eq!(longest("{o|a|das $winner}"), 3 + 1 + 9);
    }

    #[test]
    fn a_gap_that_nobody_can_fill_is_named() {
        let allowed = [WINNER, SCORE];
        let cases = [
            ("{$winer} won", "{$winer}"),
            ("{$winner} and {$loser}", "{$loser}"),
            ("{winner}", "{winner}"),
            ("It ends {$winner", "{"),
            ("It ends }", "}"),
            ("{}", "{}"),
            ("{o|a $loser}", "{o|a $loser}"),
            ("{$loser: o|a}", "{$loser: o|a}"),
            ("{o $winner}", "{o $winner}"),
            ("{$winner: o}", "{$winner: o}"),
            ("{o|a winner}", "{o|a winner}"),
            // Only a name has a gender.
            ("{o|a $score}", "{o|a $score}"),
            ("{$score: seguido|seguida}", "{$score: seguido|seguida}"),
            ("{one/}", "{one/}"),
            ("{one/$winner}", "{one/$winner}"),
            ("{one/o|a}", "{one/o|a}"),
        ];
        for (text, found) in cases {
            assert_eq!(Template::new(text, &allowed), Err(found.to_owned()));
        }
    }
}
