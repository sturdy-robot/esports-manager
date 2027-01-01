// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::fmt;

use crate::Forms;

/// Something that only the game knows, and writes in the middle of a text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Fill {
    /// The team that won.
    Winner,
    /// The team that lost.
    Loser,
    /// The games that each one won.
    Score,
    /// The tournament.
    League,
    /// How many matches the streak has.
    Streak,
}

impl Fill {
    /// Every one, in order.
    pub const ALL: [Self; 5] = [
        Self::Winner,
        Self::Loser,
        Self::Score,
        Self::League,
        Self::Streak,
    ];

    /// Whether it is a name, so that the words around it follow its gender.
    const fn is_name(self) -> bool {
        match self {
            Self::Winner | Self::Loser | Self::League => true,
            Self::Score | Self::Streak => false,
        }
    }
}

/// As a text has it, such as `{$winner}`.
impl fmt::Display for Fill {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Winner => "{$winner}",
            Self::Loser => "{$loser}",
            Self::Score => "{$score}",
            Self::League => "{$league}",
            Self::Streak => "{$streak}",
        })
    }
}

/// A piece of a text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Part {
    /// Words to show as they are.
    Text(String),
    /// Something to fill in.
    Fill(Fill),
    /// A word that follows the gender of a name.
    Form(Forms, Fill),
}

/// A text with gaps that the game fills in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Template(Vec<Part>);

impl Template {
    /// Reads a text such as `{$winner} win again`.
    ///
    /// A word that follows the gender of a name has all its forms: before the name,
    /// as in `{o|a $winner}`, or without it, as in `{$winner: cansado|cansada}`.
    ///
    /// # Errors
    ///
    /// Returns the part between braces that isn't one of `allowed`, or the brace
    /// that has no other.
    pub fn new(text: &str, allowed: &[Fill]) -> Result<Self, String> {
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

    /// Its parts, in order.
    #[must_use]
    pub fn parts(&self) -> &[Part] {
        &self.0
    }
}

/// Reads what is between two braces, with them.
fn read_gap(written: &str, allowed: &[Fill]) -> Option<Vec<Part>> {
    let fill = |name: &str| {
        let gap = format!("{{{name}}}");
        allowed.iter().copied().find(|fill| fill.to_string() == gap)
    };
    let name = |text: &str| fill(text).filter(|fill| fill.is_name());
    let inside = written.strip_prefix('{')?.strip_suffix('}')?;
    if let Some(fill) = fill(inside) {
        return Some(vec![Part::Fill(fill)]);
    }
    if let Some((of, forms)) = inside.split_once(": ") {
        return Some(vec![Part::Form(Forms::new(forms)?, name(of)?)]);
    }
    let (forms, of) = inside.rsplit_once(' ')?;
    let of = name(of)?;
    Some(vec![
        Part::Form(Forms::new(forms)?, of),
        Part::Text(" ".to_owned()),
        Part::Fill(of),
    ])
}

/// In the form that [`Template::new`] reads.
impl fmt::Display for Template {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.iter().try_for_each(|part| match part {
            Part::Text(text) => formatter.write_str(text),
            Part::Fill(fill) => fill.fmt(formatter),
            Part::Form(forms, of) => {
                let name = of.to_string();
                write!(formatter, "{}: {forms}}}", name.trim_end_matches('}'))
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{Fill, Part, Template};
    use crate::Forms;

    #[test]
    fn a_text_has_words_and_gaps() {
        let text = "{$winner} beat {$loser}{$score}. Again.";
        let template = Template::new(text, &Fill::ALL).unwrap();
        let words = |text: &str| Part::Text(text.to_owned());
        let parts = [
            Part::Fill(Fill::Winner),
            words(" beat "),
            Part::Fill(Fill::Loser),
            Part::Fill(Fill::Score),
            words(". Again."),
        ];
        assert_eq!(template.parts(), parts);
        assert_eq!(template.to_string(), text);
        let plain = Template::new("No gaps", &[]).unwrap();
        assert_eq!(plain.parts(), [words("No gaps")]);
    }

    // spec: PKGE-032
    #[test]
    fn a_word_can_follow_the_gender_of_a_name() {
        let template = Template::new("{O|A $winner}, {$loser: fora|longe}", &Fill::ALL).unwrap();
        let form = |text, of| Part::Form(Forms::new(text).unwrap(), of);
        let parts = [
            form("O|A", Fill::Winner),
            Part::Text(" ".to_owned()),
            Part::Fill(Fill::Winner),
            Part::Text(", ".to_owned()),
            form("fora|longe", Fill::Loser),
        ];
        assert_eq!(template.parts(), parts);
        // A save keeps the text, and reads the same thing back.
        let again = Template::new(&template.to_string(), &Fill::ALL);
        assert_eq!(again.unwrap(), template);
    }

    #[test]
    fn only_a_name_has_a_gender() {
        for name in ["winner", "loser", "league"] {
            let text = format!("{{o|a ${name}}}");
            assert!(Template::new(&text, &Fill::ALL).is_ok(), "{text}");
        }
        for text in ["{o|a $score}", "{$streak: seguido|seguida}"] {
            assert_eq!(Template::new(text, &Fill::ALL), Err(text.to_owned()));
        }
    }

    #[test]
    fn every_gap_can_be_written() {
        for fill in Fill::ALL {
            let template = Template::new(&fill.to_string(), &Fill::ALL).unwrap();
            assert_eq!(template.parts(), [Part::Fill(fill)]);
        }
    }

    #[test]
    fn a_gap_that_nobody_can_fill_is_named() {
        let allowed = [Fill::Winner];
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
        ];
        for (text, found) in cases {
            assert_eq!(Template::new(text, &allowed), Err(found.to_owned()));
        }
    }
}
