// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The days of the week in the languages that the game knows.

use domain::{Locale, Weekday, WordGender};

/// A day of the week in the middle of a sentence, and the gender that the words
/// around it follow. A language that the game doesn't know gets the English word.
pub(super) fn weekday(day: Weekday, language: &Locale) -> (&'static str, WordGender) {
    use WordGender::{Feminine, Masculine};
    if language.language() == "pt" {
        return match day {
            Weekday::Monday => ("segunda-feira", Feminine),
            Weekday::Tuesday => ("terça-feira", Feminine),
            Weekday::Wednesday => ("quarta-feira", Feminine),
            Weekday::Thursday => ("quinta-feira", Feminine),
            Weekday::Friday => ("sexta-feira", Feminine),
            Weekday::Saturday => ("sábado", Masculine),
            Weekday::Sunday => ("domingo", Masculine),
        };
    }
    let word = match day {
        Weekday::Monday => "Monday",
        Weekday::Tuesday => "Tuesday",
        Weekday::Wednesday => "Wednesday",
        Weekday::Thursday => "Thursday",
        Weekday::Friday => "Friday",
        Weekday::Saturday => "Saturday",
        Weekday::Sunday => "Sunday",
    };
    (word, WordGender::default())
}

#[cfg(test)]
mod tests {
    use domain::{Date, Locale, WordGender};

    use super::weekday;

    #[test]
    fn a_day_has_its_word_and_gender() {
        let week = |language: &str| {
            let language = Locale::new(language).unwrap();
            let days = (1..=7).map(|day| Date::constant(2027, 2, day).weekday());
            days.map(|day| weekday(day, &language)).collect::<Vec<_>>()
        };
        let words = |language: &str| {
            let words = week(language).into_iter().map(|(word, _)| word);
            words.collect::<Vec<_>>().join(" ")
        };
        let english = "Monday Tuesday Wednesday Thursday Friday Saturday Sunday";
        assert_eq!(words("en"), english);
        assert_eq!(words("ko"), english);
        assert_eq!(
            words("pt-BR"),
            "segunda-feira terça-feira quarta-feira quinta-feira sexta-feira sábado domingo"
        );
        let feminine = week("pt-BR").into_iter();
        let feminine = feminine.filter(|(_, gender)| *gender == WordGender::Feminine);
        assert_eq!(feminine.count(), 5);
    }
}
