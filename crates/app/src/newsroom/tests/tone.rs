// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

/// A save with a harsh title, which the news used before the others.
fn with_harsh_title() -> OneTeam {
    let mut save = save(&[]);
    let harsh = Rule {
        is_harsh: true,
        ..rule(Place::Title, Subject::Any)
    };
    add(&mut save.news, "harsh", harsh, &[]);
    save
}

// spec: NEWS-014
#[test]
fn only_harsher_news_is_harsh_on_the_users_team() {
    let with_harsh = |effects: &[Effect], result: DayResult| {
        let mut save = with_harsh_title();
        save.effects = effects.iter().copied().collect();
        // Only a user who gets it on purpose sees it before the others.
        let harsh = &"excerpt:harsh".parse().unwrap();
        save.news.excerpts.get_mut(harsh).unwrap().last_used = Some(1);
        told_title(&mut save, &result)
    };
    let lost = || result("strong", "us", (1, 0), 600);
    let won = || result("us", "strong", (1, 0), 600);
    let background = [Effect::HarsherNews];
    assert_eq!(with_harsh(&background, lost()), "harsh");
    assert_eq!(with_harsh(&[], lost()), "any");
    assert_eq!(with_harsh(&background, won()), "any");
    let mut next_season = lost();
    next_season.due.id.season = 2;
    assert_eq!(with_harsh(&background, next_season), "any");
}

#[test]
fn nobody_is_harsh_by_accident() {
    let mut save = with_harsh_title();
    save.news
        .excerpts
        .retain(|id, one| id.to_string() == "excerpt:harsh" || one.rule.place != Place::Title);
    let ours = result("strong", "us", (1, 0), 600);
    let other = result("strong", "weak", (1, 0), 600);
    let articles = written(&mut save, &[ours, other]);
    assert_eq!(articles.len(), 1);
    assert_eq!(of_match(&articles[0]).about.loser.to_string(), "team:weak");
}

// spec: NEWS-023
#[test]
fn a_favourite_that_loses_abroad_can_get_harsh_news() {
    let titles = |region: &str, chance| {
        let titles = (0..20).map(|days| {
            let mut save = with_harsh_title();
            let strong = &"team:strong".parse().unwrap();
            save.rivals.get_mut(strong).unwrap().region = region.parse().unwrap();
            let lost = result("strong", "us", (1, 0), chance);
            let day = days_later(today(), days);
            let articles = about_matches(&mut save, day, &[lost], &[]).unwrap();
            names(&articles[0]).remove(0)
        });
        titles.collect::<BTreeSet<_>>()
    };
    assert!(titles("region:korea", 400).contains("harsh"));
    assert!(!titles("region:korea", 500).contains("harsh"));
    assert!(!titles("region:brazil", 400).contains("harsh"));
}

#[test]
fn a_portal_takes_the_side_of_its_region() {
    let titles = |of_portal: Option<&str>, winner: &str, loser: &str| {
        let mut save = save(&[]);
        let strong = &"team:strong".parse().unwrap();
        save.rivals.get_mut(strong).unwrap().region = "region:korea".parse().unwrap();
        for (name, side) in [("pride", RegionSide::Won), ("grief", RegionSide::Lost)] {
            let one = Rule {
                side: Some(side),
                ..rule(Place::Title, Subject::Any)
            };
            add(&mut save.news, name, one, &[]);
        }
        // Only these two, so a portal without a side has nothing to say.
        let any = "excerpt:any".parse().unwrap();
        save.news.excerpts.remove(&any);
        let site = "portal:site".parse().unwrap();
        let region = of_portal.map(|region| region.parse().unwrap());
        save.news.portals.insert(site, region);
        told(&mut save, &[result(winner, loser, (1, 0), 600)])
    };
    let brazil = Some("region:brazil");
    assert_eq!(titles(brazil, "us", "strong"), ["pride"]);
    assert_eq!(titles(brazil, "strong", "us"), ["grief"]);
    let nothing: [&str; 0] = [];
    assert_eq!(titles(brazil, "us", "weak"), nothing);
    assert_eq!(titles(None, "us", "strong"), nothing);
    // The user works in Brazil, so they don't read this one.
    assert_eq!(titles(Some("region:korea"), "strong", "us"), nothing);
}
