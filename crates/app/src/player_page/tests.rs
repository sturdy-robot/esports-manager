// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use domain::{BestOf, Language, LanguageLevel, Mark, Match, Morale, Name, Score, Skill, Trust};
use moba::{GameRecord, PlayerRecord, Skills, TeamRecord, Weights};

use super::{
    Importance, MatchTotals, PlayerPage, Rating, SkillLine, SkillName, Teammate, player_page,
    player_pictures,
};
use crate::save::fake::{Broken, OneTeam, broken, personality};
use crate::test_world::career::id;
use crate::test_world::{content, player, world};
use crate::{
    Approach, Description, Ending, GameRecords, Image, ImageFormat, KeptTalk, MoraleStep, OvrRange,
    PlayerForm, Talk, TrustStep,
};

/// Ana and Bia play for the user, Caio for another team, and Davi for nobody.
fn save() -> OneTeam {
    let mut davi = player("Davi", "2006-03-14", "team:us", 60);
    davi.team = None;
    let mut ana = player("Ana", "2006-03-14", "team:us", 80);
    ana.person.full_name = Name::new("Ana Souza");
    ana.person.languages = [("en", LanguageLevel::Basic), ("pt", LanguageLevel::Native)]
        .map(|(code, level)| (Language::new(code).unwrap(), level))
        .into();
    let mut save = OneTeam::us(
        None,
        content([
            ("player:ana", ana),
            ("player:bia", player("Bia", "2003-03-14", "team:us", 70)),
            ("player:caio", player("Caio", "2004-03-14", "team:weak", 60)),
            ("player:davi", davi),
        ]),
    );
    save.rivals = world().teams;
    save
}

fn page(save: &mut OneTeam, who: &str) -> PlayerPage {
    let page = player_page(save, &format!("player:{who}"));
    page.unwrap().unwrap()
}

fn record(who: &str, mark: Mark) -> PlayerRecord {
    PlayerRecord {
        player: format!("player:{who}").parse().unwrap(),
        kills: 3,
        deaths: 1,
        assists: 4,
        multi_kill: None,
        mark,
    }
}

/// The next match, which Strong loses or wins at home against us. Each mark is a
/// game of Ana.
fn plays(save: &mut OneTeam, day: &str, score: (u8, u8), marks: &[Mark]) {
    let team = |players| TeamRecord {
        lead: None,
        players,
    };
    let games = marks.iter().map(|mark| GameRecord {
        minutes: 30,
        has_first_won: true,
        teams: (
            team(vec![record("zeca", Mark::Perfect)]),
            team(vec![record("ana", *mark)]),
        ),
        bad_call: None,
    });
    let best_of = BestOf::new(3).unwrap();
    let game = Match {
        date: day.parse().unwrap(),
        best_of,
        teams: ("team:strong".parse().unwrap(), "team:us".parse().unwrap()),
    };
    let number = u16::try_from(save.games.len() + 1).unwrap();
    let games = GameRecords::Moba(games.collect());
    save.games.push((id("cup", number), games));
    let score = Score::new(best_of, score.0, score.1).unwrap();
    save.results.insert(0, (game, score));
}

/// A talk that the user answered, unless it is still open.
fn talk(number: u32, who: &str, approach: Option<Approach>) -> KeptTalk {
    let asked = "2027-02-09".parse().unwrap();
    KeptTalk {
        number,
        talk: Talk {
            player: format!("player:{who}").parse().unwrap(),
            topic: domain::Topic::SurpriseWin,
            rival: "team:strong".parse().unwrap(),
            asked,
        },
        ending: approach.map(|approach| Ending {
            day: asked,
            approach: Some(approach.into()),
            outcome: domain::Outcome::Good,
        }),
    }
}

// spec: PLYR-014
#[test]
fn only_a_player_with_a_full_name_shows_one() {
    let mut save = save();
    let names = ["ana", "bia"].map(|who| {
        let page = page(&mut save, who);
        (page.nickname, page.full_name)
    });
    let expected = [("Ana", Some("Ana Souza")), ("Bia", None)];
    assert_eq!(
        names,
        expected.map(|(nickname, name)| (nickname.to_owned(), name.map(str::to_owned)))
    );
}

#[test]
fn a_page_says_who_a_player_is() {
    let page = page(&mut save(), "ana");
    assert_eq!(
        (&*page.id, page.age, &*page.country),
        ("player:ana", 20, "BR")
    );
    assert_eq!((&*page.role.name, &*page.team.unwrap().name), ("Mid", "Us"));
    let languages = page.languages.iter().map(|one| (&*one.code, one.level));
    let expected = [
        ("pt", crate::LanguageLevel::Native),
        ("en", crate::LanguageLevel::Basic),
    ];
    assert_eq!(languages.collect::<Vec<_>>(), expected);
}

// spec: PLYR-002
#[test]
fn personality_is_words_for_everyone() {
    let mut save = save();
    for who in ["ana", "caio"] {
        let id = format!("player:{who}").parse().unwrap();
        save.personalities
            .insert(id, personality([50, 50, 97, 12, 50, 50]));
    }
    assert_eq!(page(&mut save, "ana").known, []);
    save.talks = vec![
        talk(1, "ana", Some(Approach::Listen)),
        talk(2, "ana", None),
        talk(3, "bia", Some(Approach::Listen)),
    ];
    let own = page(&mut save, "ana");
    // Each talk teaches one thing.
    assert_eq!(own.known, [Description::HotHeaded]);
    // Nobody talked to someone of another team.
    let rival = page(&mut save, "caio");
    assert_eq!(rival.known, []);
    for page in [own, rival] {
        let sent = format!("{page:?}");
        assert!(!sent.contains("97") && !sent.contains("12"), "{sent}");
    }
}

// spec: PLYR-003
#[test]
fn skills_are_exact_only_for_our_own_players() {
    let mut save = save();
    let own = page(&mut save, "ana");
    assert_eq!(own.ovr, Rating::Exact(80));
    let all = || own.moba_skills.iter().chain(&own.general_skills);
    assert!(all().all(|line| line.rating == Rating::Exact(80)));
    assert_eq!((own.moba_skills.len(), own.general_skills.len()), (10, 4));
    let names = (own.moba_skills[0].skill, own.general_skills[0].skill);
    assert_eq!(names, (SkillName::Laning, SkillName::Mentality));
    for who in ["caio", "davi"] {
        let other = page(&mut save, who);
        let skills = other.moba_skills.iter().chain(&other.general_skills);
        let mut least = Vec::new();
        for rating in skills.map(|line| line.rating).chain([other.ovr]) {
            let Rating::Range(OvrRange { least: from, most }) = rating else {
                panic!("{rating:?}");
            };
            assert!(from <= 60 && most >= 60 && most - from == 4);
            least.push(from);
        }
        // Each skill has its own place in its range.
        least.sort_unstable();
        least.dedup();
        assert!(least.len() > 1);
        assert_eq!(other.own, None);
    }
}

#[test]
fn an_analyst_knows_only_the_ovr_better() {
    let mut save = save();
    save.effects = [domain::Effect::CloseRivalRanges].into();
    let rival = page(&mut save, "caio");
    let width = |rating: Rating| match rating {
        Rating::Exact(_) => 0,
        Rating::Range(range) => range.most - range.least,
    };
    assert_eq!(width(rival.ovr), 2);
    assert!(rival.moba_skills.iter().all(|line| width(line.rating) == 4));
}

#[test]
fn the_best_skills_come_first_in_what_the_user_sees() {
    let mut save = save();
    let ana = save.content.players.get_mut(&"player:ana".parse().unwrap());
    let skills = &mut ana.unwrap().skills;
    let skill = |value| Skill::new(value).unwrap();
    skills.game_sense = skill(99);
    skills.general.focus = skill(95);
    skills.laning = skill(90);
    let best = page(&mut save, "ana").best_skills;
    let names: Vec<SkillName> = best.iter().map(|line| line.skill).collect();
    let expected = [
        SkillName::GameSense,
        SkillName::Focus,
        SkillName::Laning,
        SkillName::Farming,
    ];
    assert_eq!(names, expected);
}

#[test]
fn a_skill_says_how_much_it_counts_in_the_role() {
    let mut save = save();
    let mut weights = Skills::all(0);
    weights.laning = 3;
    weights.farming = 2;
    weights.reflexes = 1;
    let mid = save.content.roles.get_mut(&"role:mid".parse().unwrap());
    mid.unwrap().weights = Weights::new(weights).unwrap();
    let page = page(&mut save, "ana");
    let counts = |lines: &[SkillLine]| -> Vec<Importance> {
        lines.iter().take(4).map(|line| line.counts).collect()
    };
    let expected = [
        Importance::High,
        Importance::Medium,
        Importance::Low,
        Importance::None,
    ];
    assert_eq!(counts(&page.moba_skills), expected);
    assert_eq!(counts(&page.general_skills), [Importance::None; 4]);
}

// spec: PLYR-008
#[test]
fn a_page_has_every_match_of_the_player() {
    let mut save = save();
    plays(&mut save, "2027-01-30", (0, 2), &[Mark::Bad, Mark::Bad]);
    let marks = [Mark::Excellent, Mark::Awesome, Mark::Good];
    plays(&mut save, "2027-02-06", (2, 1), &marks);
    let ours = page(&mut save, "ana");
    let days: Vec<&str> = ours.matches.iter().map(|one| &*one.day).collect();
    assert_eq!(days, ["2027-02-06", "2027-01-30"]);
    let last = &ours.matches[0];
    assert_eq!((&*last.rival.name, last.score), ("Strong", (1, 2)));
    assert_eq!((last.kills, last.deaths, last.assists), (9, 3, 12));
    // A good match in a defeat.
    assert_eq!(last.mark, crate::Mark::Awesome);
    let totals = MatchTotals {
        played: 2,
        won: 1,
        games: (3, 2),
    };
    assert_eq!(ours.totals, totals);
    assert_eq!(ours.form, Some(PlayerForm::Steady));
    // Someone who didn't play has nothing.
    let bia = page(&mut save, "bia");
    assert_eq!((bia.matches.len(), bia.form), (0, None));
    assert_eq!(bia.totals, MatchTotals::default());
}

#[test]
fn a_defeat_is_not_a_win() {
    let mut save = save();
    // Ana's team is the second one.
    for (day, score) in [
        ("2027-01-16", (0, 2)),
        ("2027-01-23", (1, 2)),
        ("2027-01-30", (2, 0)),
    ] {
        plays(&mut save, day, score, &[Mark::Good]);
    }
    let totals = page(&mut save, "ana").totals;
    assert_eq!((totals.played, totals.won), (3, 2));
}

#[test]
fn only_our_own_players_show_how_they_feel_and_their_talks() {
    let mut save = save();
    let ana = || "player:ana".parse().unwrap();
    save.morale = [(ana(), Morale::new(15).unwrap())].into();
    save.trust = [(ana(), Trust::new(85).unwrap())].into();
    save.talks = vec![
        talk(1, "ana", Some(Approach::Listen)),
        talk(2, "ana", None),
        talk(3, "bia", None),
        talk(4, "bia", Some(Approach::Listen)),
    ];
    let own = page(&mut save, "ana").own.unwrap();
    assert_eq!(
        (own.morale, own.trust),
        (MoraleStep::VeryLow, TrustStep::Full)
    );
    assert_eq!((own.talks.open.len(), own.talks.over.len()), (1, 1));
    assert_eq!(own.talks.open[0].number, 2);
    assert_eq!(own.talks.over[0].number, 1);
    let bia = page(&mut save, "bia").own.unwrap();
    assert_eq!((bia.morale, bia.trust), (MoraleStep::Okay, TrustStep::Some));
}

#[test]
fn a_page_leads_to_the_players_beside_this_one() {
    let mut save = save();
    let teammate = |id: &str, nickname: &str| {
        Some(Teammate {
            id: id.to_owned(),
            nickname: nickname.to_owned(),
        })
    };
    let ana = page(&mut save, "ana");
    assert_eq!(
        (ana.before, ana.after),
        (None, teammate("player:bia", "Bia"))
    );
    let bia = page(&mut save, "bia");
    assert_eq!(
        (bia.before, bia.after),
        (teammate("player:ana", "Ana"), None)
    );
    let davi = page(&mut save, "davi");
    assert_eq!((davi.before, davi.after, davi.team), (None, None, None));
}

#[test]
fn a_page_has_the_pictures_of_the_team() {
    let mut save = save();
    let image = |byte| Image {
        format: ImageFormat::Png,
        bytes: vec![byte],
    };
    save.pictures = [("player:ana".parse().unwrap(), image(1))].into();
    save.rival_pictures = [("player:caio".parse().unwrap(), image(2))].into();
    let mut shown = |id: &str| -> Vec<String> {
        player_pictures(&mut save, id)
            .unwrap()
            .into_keys()
            .collect()
    };
    assert_eq!(shown("player:bia"), ["player:ana"]);
    assert_eq!(shown("player:caio"), ["player:caio"]);
    for nobody in ["player:davi", "player:nobody", "Ana"] {
        assert_eq!(shown(nobody), Vec::<String>::new());
    }
}

#[test]
fn nobody_has_no_page() {
    for id in ["player:nobody", "team:us", "Ana", ""] {
        assert_eq!(player_page(&mut save(), id), Ok(None));
    }
}

#[test]
fn a_damaged_save_has_no_page() {
    assert_eq!(player_page(&mut Broken, "player:ana"), Err(broken()));
    assert_eq!(player_pictures(&mut Broken, "player:ana"), Err(broken()));
}
