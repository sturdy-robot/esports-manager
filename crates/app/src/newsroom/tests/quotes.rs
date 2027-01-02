// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

/// A site that can introduce someone of both teams, and its only quote.
fn with_quote(voice: Voice, when: &[&str], nature: Option<Description>) -> OneTeam {
    let mut save = save(&[]);
    let gaps = [Gap::SPEAKER, Gap::SPEAKER_ROLE];
    for (name, place) in [("i_won", Place::WinnerSays), ("i_lost", Place::LoserSays)] {
        add(&mut save.news, name, rule(place, Subject::Any), &gaps[..1]);
    }
    let quote = AvailableQuote {
        rule: QuoteRule {
            voice,
            nature,
            when: when.iter().map(|name| fact(name)).collect(),
            unless: Vec::new(),
        },
        gaps: [Gap::PLAYER]
            .into_iter()
            .filter(|_| !when.is_empty())
            .collect(),
        last_used: None,
    };
    save.news.quotes = [("quote:only".parse().unwrap(), quote)].into();
    save
}

/// A match in which Ana and Bia beat Caio and Davi, or lost to them.
fn played(is_won: bool) -> DayResult {
    let score = if is_won { (1, 0) } else { (0, 1) };
    let mut one = result("us", "weak", score, 600);
    let mut game = game();
    game.has_first_won = is_won;
    one.games = GameRecords::Moba(vec![game]);
    one
}

/// Who speaks, and about whom.
fn who_speaks(save: &mut OneTeam, result: &DayResult) -> Option<(String, Option<String>)> {
    let articles = written(save, from_ref(result));
    let mut excerpts = of_match(&articles[0]).excerpts.iter();
    let one = excerpts.find(|one| one.said.is_some())?;
    let name = |gap: &str| {
        let Value::Player(player) = one.values.get(gap)? else {
            return None;
        };
        Some(player.to_string())
    };
    Some((name("speaker")?, name("player")))
}

// spec: PRES-004
#[test]
fn nobody_is_asked_after_a_bad_match() {
    let mut save = with_quote(Voice::Loser, &[], None);
    save.news.storylines.clear();
    let losing = rule(Place::Title, Subject::Facts(vec![fact("BadDay")]));
    add(&mut save.news, "bad", losing, &[]);
    let of_any = save.news.excerpts.get_mut(&"excerpt:any".parse().unwrap());
    of_any.unwrap().last_used = Some(9);
    // Caio's match was terrible.
    let davi = Some(("player:davi".to_owned(), None));
    assert_eq!(who_speaks(&mut save, &played(true)), davi);

    let mut won = played(true);
    let GameRecords::Moba(games) = &mut won.games;
    games[0].teams.1.players[1].mark = Mark::Bad;
    assert_eq!(who_speaks(&mut save, &won), None);
}

#[test]
fn a_teammate_talks_about_the_best_player() {
    let mut save = with_quote(Voice::Teammate, &["Best"], None);
    let ana = Some(("player:ana".to_owned(), Some("player:bia".to_owned())));
    assert_eq!(who_speaks(&mut save, &played(true)), ana);
}

#[test]
fn a_modest_quote_needs_a_modest_player() {
    let mut save = with_quote(Voice::Winner, &[], Some(Description::Modest));
    assert_eq!(who_speaks(&mut save, &played(true)), None);
    let modest = personality([50, 50, 50, 50, 20, 50]);
    save.personalities = [("player:ana".parse().unwrap(), modest)].into();
    let ana = Some(("player:ana".to_owned(), None));
    assert_eq!(who_speaks(&mut save, &played(true)), ana);
}

#[test]
fn quotes_take_turns() {
    let mut save = with_quote(Voice::Winner, &[], None);
    let id = |name: &str| format!("quote:{name}").parse().unwrap();
    let other = save.news.quotes[&id("only")].clone();
    save.news.quotes.insert(id("other"), other);
    let mut last = None;
    for _ in 0..4 {
        let article = written(&mut save, &[played(true)]).remove(0);
        let excerpts = &of_match(&article).excerpts;
        let said = excerpts.iter().find_map(|one| one.said.as_ref());
        let said = Some(said.unwrap().id.clone());
        assert_ne!(said, last);
        last = said;
        save.news.note(&article);
    }
}

#[test]
fn an_introduction_knows_the_role() {
    let mut save = with_quote(Voice::Player, &["Best"], None);
    let intro = save
        .news
        .excerpts
        .get_mut(&"excerpt:i_won".parse().unwrap());
    intro.unwrap().gaps.insert(Gap::SPEAKER_ROLE);
    // Nobody knows what Bia plays, so these words don't fit.
    assert_eq!(who_speaks(&mut save, &played(true)), None);
    let bia = player("Bia", "2006-03-14", "team:us", 70);
    save.content = crate::test_world::content([("player:bia", bia)]);
    let articles = written(&mut save, &[played(true)]);
    let last = of_match(&articles[0]).excerpts.last().unwrap();
    let role = Value::Role("role:mid".parse().unwrap());
    assert_eq!(last.values.get("speaker_role"), Some(&role));
}
