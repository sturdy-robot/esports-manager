// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! A save keeps a world and gives it back.

#[cfg(test)]
mod small;
#[cfg(test)]
mod tamper;

use std::fs;

use app::{
    CoachPicture, GenreContent, Image, ImageFormat, KeptMatch, KeptTournament, Now, Save,
    first_draws,
};
use db::{SaveError, SaveFile};
use diesel::dsl::{select, sql};
use diesel::sql_types::Text;
use diesel::{Connection, RunQueryDsl, SqliteConnection};
use domain::{Effect, Key, Score};
use helper::{STAMP, create, create_with, new_save};
use small::{coach, drawn, now, world};
use tamper::tamper;

#[cfg(test)]
mod helper {
    use std::path::{Path, PathBuf};

    use app::{CoachPicture, Now, first_draws};
    use db::{Beginning, SaveError, SaveFile, Stamp};
    use tempfile::TempDir;

    use crate::small::{coach, drawn, now, world};

    /// Both numbers are too large for a signed one.
    pub(crate) const STAMP: Stamp = Stamp {
        career: u64::MAX,
        seed: u64::MAX - 1,
        made: 1_798_675_200_000,
    };

    pub(crate) fn create(file: &Path, now: &Now) -> Result<SaveFile, SaveError> {
        create_with(file, &drawn(), now)
    }

    pub(crate) fn create_with(
        file: &Path,
        picture: &CoachPicture,
        now: &Now,
    ) -> Result<SaveFile, SaveError> {
        let world = world();
        let beginning = Beginning {
            stamp: STAMP,
            coach: &coach(),
            picture,
            now,
            draws: &first_draws(&world, STAMP.seed),
            characters: &std::collections::BTreeMap::new(),
        };
        SaveFile::create(file, &world, beginning)
    }

    pub(crate) fn new_save() -> (TempDir, PathBuf) {
        let home = tempfile::tempdir().unwrap();
        let file = home.path().join("a save.sqlite");
        create(&file, &now()).unwrap();
        (home, file)
    }
}

#[test]
fn a_save_gives_back_the_world_it_was_made_from() {
    let (_home, file) = new_save();
    let mut save = SaveFile::open(&file).unwrap();
    assert_eq!(save.now().unwrap(), now());
    let world = world();
    let GenreContent::Moba(content) = world.genre;
    for (id, team) in world.teams {
        let logo = world.logos.get(&id).cloned();
        assert_eq!(save.team(&id).unwrap(), (team, logo));
        let mut expected = content.clone();
        expected
            .players
            .retain(|_, player| player.team.as_ref() == Some(&id));
        assert!(!expected.players.is_empty());
        let mut pictures = world.pictures.clone();
        pictures.retain(|player, _| expected.players.contains_key(player));
        assert!(!pictures.is_empty());
        assert_eq!(save.pictures_of(&id).unwrap(), pictures);
        assert_eq!(save.players_of(&id).unwrap(), GenreContent::Moba(expected));
    }
}

/// The streamer comes from a mod, which may be gone when the save opens.
// spec: GAME-005
// spec: GAME-015
#[test]
fn a_save_gives_back_its_coach_and_its_stamp() {
    let (_home, file) = new_save();
    let mut save = SaveFile::open(&file).unwrap();
    assert_eq!(save.stamp().unwrap(), STAMP);
    assert_eq!(save.seed(), Ok(STAMP.seed));
    let (kept, background) = save.coach().unwrap();
    assert_eq!(kept, coach());
    let expected = world().backgrounds.remove(&kept.background);
    assert_eq!(save.effects(), Ok(background.effects.clone()));
    assert_eq!(Some(background), expected);
}

#[test]
fn a_save_gives_back_its_tournaments() {
    let (_home, file) = new_save();
    let mut save = SaveFile::open(&file).unwrap();
    let world = world();
    assert_eq!(world.tournaments.len(), 2);
    let mut all = save.tournaments().unwrap();
    for (id, tournament) in world.tournaments {
        let region = tournament.region.as_ref();
        let kept = KeptTournament {
            region: region.and_then(|region| world.regions.get(region).cloned()),
            logo: world.tournament_logos.get(&id).cloned(),
            tournament,
        };
        assert_eq!(kept.region.is_some(), id.to_string() == "tournament:league");
        assert_eq!(all.remove(&id).as_ref(), Some(&kept));
        assert_eq!(save.tournament(&id), Ok(Some(kept)));
    }
    assert_eq!(all.len(), 0);
    let none = save.tournament(&"tournament:none".parse().unwrap());
    assert_eq!(none, Ok(None));
}

#[test]
fn a_save_gives_back_the_matches_of_one_split() {
    let (_home, file) = new_save();
    let mut save = SaveFile::open(&file).unwrap();
    let draws = first_draws(&world(), STAMP.seed);
    assert_eq!(draws.len(), 8);
    for (id, tournament) in world().tournaments {
        let (split, _) = tournament.splits.iter().next().unwrap();
        let own = draws.iter().filter(|one| one.id.tournament == id);
        let expected: Vec<_> = own
            .map(|one| KeptMatch {
                stage: one.id.stage.clone(),
                number: one.id.number,
                game: one.game.clone(),
                score: None,
            })
            .collect();
        assert_eq!(expected.len(), 4);
        assert_eq!(save.matches(&id, split).unwrap(), expected);
    }
    for (id, tournament) in world().tournaments {
        let later = tournament.splits.iter().skip(1);
        let later: Vec<_> = later
            .map(|(split, _)| save.matches(&id, split).unwrap())
            .collect();
        assert_eq!(later, [[]]);
    }
}

#[test]
fn a_save_gives_back_a_score() {
    let (_home, file) = new_save();
    let scores = || {
        let mut save = SaveFile::open(&file).unwrap();
        let split = Key::new("winter").unwrap();
        let league = "tournament:league".parse().unwrap();
        let matches = save.matches(&league, &split).unwrap();
        let games = |one: &KeptMatch| one.score.map(Score::games);
        matches.iter().map(games).collect::<Vec<_>>()
    };
    let first = "WHERE number = 1";
    tamper(
        &file,
        &format!("UPDATE matches SET first_games = 1, second_games = 2 {first}"),
    );
    assert_eq!(scores(), [Some((1, 2)), None, None, None]);
    // Another season has its own matches.
    tamper(&file, &format!("UPDATE matches SET season = 2 {first}"));
    assert_eq!(scores(), [None, None, None]);
}

/// If this fails, careers that players already have can't be opened.
#[test]
fn the_words_for_sides_kinds_and_days_never_change() {
    let (_home, file) = new_save();
    let mut connection = SqliteConnection::establish(file.to_str().unwrap()).unwrap();
    for (query, kept) in [
        (
            "SELECT group_concat(first_side || ' ' || second_side, ', ' ORDER BY stage, place) FROM bracket_matches WHERE stage = 2",
            "seed:1 seed:2, winner:first loser:first",
        ),
        (
            "SELECT group_concat(kind, ', ' ORDER BY id) FROM stages WHERE split = 1",
            "round_robin, bracket, bracket",
        ),
        (
            "SELECT group_concat(weekday, ', ' ORDER BY weekday) FROM round_robin_days WHERE stage = 1",
            "6, 7",
        ),
    ] {
        let text: String = select(sql::<Text>(&format!("({query})")))
            .get_result(&mut connection)
            .unwrap();
        assert_eq!(text, kept);
    }
}

// spec: GAME-012
#[test]
fn a_save_gives_back_the_picture_of_its_coach() {
    let own = |format| {
        CoachPicture::Own(Image {
            format,
            bytes: vec![0, 255, 7],
        })
    };
    for picture in [drawn(), own(ImageFormat::Jpeg), own(ImageFormat::Png)] {
        let home = tempfile::tempdir().unwrap();
        let file = home.path().join("a save.sqlite");
        create_with(&file, &picture, &now()).unwrap();
        let kept = SaveFile::open(&file).unwrap().coach_picture().unwrap();
        assert_eq!(kept, picture);
    }
}

/// If this fails, careers that players already have can't be opened.
#[test]
fn the_words_for_effects_never_change() {
    let words = [
        "close_rival_ranges",
        "close_solo_queue_ranges",
        "more_trust",
        "better_first_talks",
        "better_team_talks",
        "patient_board",
        "gain_fans",
        "less_trust",
        "less_trust_from_veterans",
        "fewer_offers",
        "harsher_news",
        "impatient_board",
        "lose_fans",
    ];
    let (_home, file) = new_save();
    for (word, effect) in words.into_iter().zip(Effect::ALL) {
        let sql = format!(
            "DELETE FROM background_effects;
             INSERT INTO background_effects SELECT id, '{word}' FROM backgrounds"
        );
        tamper(&file, &sql);
        let (_, background) = SaveFile::open(&file).unwrap().coach().unwrap();
        assert_eq!(background.effects, [effect].into(), "{word}");
    }
}

/// If this fails, careers that players already have can't be opened.
#[test]
fn the_words_for_picture_formats_never_change() {
    let (_home, file) = new_save();
    let us = "team:us".parse().unwrap();
    for (word, format) in ["svg", "png", "jpeg", "webp"]
        .into_iter()
        .zip(ImageFormat::ALL)
    {
        tamper(
            &file,
            &format!("UPDATE player_pictures SET format = '{word}'"),
        );
        let pictures = SaveFile::open(&file).unwrap().pictures_of(&us).unwrap();
        assert!(
            pictures.values().all(|picture| picture.format == format),
            "{word}"
        );
    }
}

#[test]
fn a_save_is_one_file() {
    let (home, file) = new_save();
    let save = SaveFile::open(&file).unwrap();
    let files = || fs::read_dir(home.path()).unwrap().count();
    assert_eq!(files(), 1);
    drop(save);
    assert_eq!(files(), 1);
}

// spec: GAME-007
#[test]
fn a_new_save_never_replaces_another() {
    let (home, file) = new_save();
    let before = fs::read(&file).unwrap();
    let again = create(&file, &now());
    assert!(matches!(again, Err(SaveError::NotCreated { .. })));
    assert_eq!(fs::read(&file).unwrap(), before);
    assert_eq!(fs::read_dir(home.path()).unwrap().count(), 1);
}

// spec: GAME-008
#[test]
fn a_save_that_fails_leaves_nothing_behind() {
    let home = tempfile::tempdir().unwrap();
    let nowhere = Now {
        team: "team:nobody".parse().unwrap(),
        ..now()
    };
    let save = create(&home.path().join("a.sqlite"), &nowhere);
    assert!(matches!(save, Err(SaveError::Refused(_))));
    assert_eq!(fs::read_dir(home.path()).unwrap().count(), 0);

    let nowhere = home.path().join("no folder/a.sqlite");
    let save = create(&nowhere, &now());
    assert!(matches!(save, Err(SaveError::NotCreated { .. })));
}

#[test]
fn a_file_that_is_not_there_is_not_made() {
    let home = tempfile::tempdir().unwrap();
    let save = SaveFile::open(&home.path().join("a.sqlite"));
    assert!(matches!(save, Err(SaveError::NotFound { .. })));
    assert_eq!(fs::read_dir(home.path()).unwrap().count(), 0);
}

// spec: GAME-009
#[test]
fn a_file_of_another_program_is_not_a_save() {
    let home = tempfile::tempdir().unwrap();
    let text = home.path().join("notes.txt");
    fs::write(&text, "Buy more keyboards. ".repeat(100)).unwrap();
    let other = home.path().join("other.sqlite");
    tamper(&other, "CREATE TABLE songs (name TEXT)");
    for file in [text, other] {
        let before = fs::read(&file).unwrap();
        let save = SaveFile::open(&file);
        assert!(matches!(save, Err(SaveError::NotASave { .. })), "{file:?}");
        assert_eq!(fs::read(&file).unwrap(), before);
    }
}

// spec: GAME-010
#[test]
fn a_save_of_another_version_does_not_open() {
    let newer = "INSERT INTO __diesel_schema_migrations (version) VALUES ('9999')";
    let older = "DELETE FROM __diesel_schema_migrations";
    for change in [newer, older] {
        let (_home, file) = new_save();
        tamper(&file, change);
        let save = SaveFile::open(&file);
        assert!(matches!(save, Err(SaveError::OtherVersion { .. })));
    }
}

/// What another program could write, and what the game says about it. A skill
/// of 0 must not become a 1, and so on.
const WRONG: &[(&str, &str)] = &[
    (
        "UPDATE coach SET name = ''",
        "`` can't be the name of the coach",
    ),
    (
        "UPDATE coach SET pronouns = 'it'",
        "`it` can't be the pronouns of the coach",
    ),
    (
        "UPDATE coach SET country = 'Brazil'",
        "`Brazil` can't be the country of the coach",
    ),
    (
        "UPDATE coach_picture SET drawn = 'me.png'",
        "`me.png` can't be the picture of the coach",
    ),
    (
        "UPDATE coach_picture SET drawn = NULL, format = 'gif', bytes = x'00'",
        "`gif` can't be the picture format of the coach",
    ),
    (
        "PRAGMA ignore_check_constraints = ON; UPDATE coach_picture SET drawn = NULL",
        "`half a picture` can't be the picture of the coach",
    ),
    (
        "DELETE FROM background_effects; UPDATE backgrounds SET id = 'king' WHERE id = 'background:streamer'; UPDATE coach SET background = 'king'",
        "`king` can't be the background of the coach",
    ),
    (
        "UPDATE backgrounds SET name = ''",
        "`` can't be the name of background:streamer",
    ),
    (
        "UPDATE backgrounds SET about = ''",
        "`` can't be the text of background:streamer",
    ),
    (
        "UPDATE background_effects SET effect = 'magic' WHERE effect = 'more_trust'",
        "`magic` can't be the effect of background:streamer",
    ),
    (
        "UPDATE career SET today = 'soon'",
        "`soon` can't be the day of the career",
    ),
    (
        "UPDATE career SET first_season = 'soon'",
        "`soon` can't be the day of the first season",
    ),
    (
        "UPDATE career SET team = 'us'",
        "`us` can't be the team of the career",
    ),
    (
        "UPDATE tournaments SET name = ''",
        "`` can't be the name of tournament:league",
    ),
    (
        "UPDATE tournaments SET full_name = ' '",
        "` ` can't be the name of tournament:league",
    ),
    (
        "UPDATE tournaments SET region = 'brazil'",
        "`brazil` can't be the region of tournament:league",
    ),
    (
        "UPDATE tournament_teams SET team = 'us' WHERE place = 1",
        "`us` can't be the team of tournament:league",
    ),
    (
        "DELETE FROM splits",
        "`nothing` can't be the splits of tournament:league",
    ),
    (
        "UPDATE splits SET key = 'The Winter' WHERE place = 1",
        "`The Winter` can't be the key of tournament:league",
    ),
    (
        "UPDATE splits SET name = ''",
        "`` can't be the name of tournament:league/winter",
    ),
    (
        "DELETE FROM stages",
        "`nothing` can't be the stages of tournament:league/winter",
    ),
    (
        "UPDATE stages SET key = 'The Finals' WHERE key = 'finals'",
        "`The Finals` can't be the key of tournament:league/winter",
    ),
    (
        "UPDATE stages SET name = '' WHERE key = 'finals'",
        "`` can't be the name of tournament:league/winter/finals",
    ),
    (
        "UPDATE stages SET kind = 'swiss' WHERE key = 'finals'",
        "`swiss` can't be the kind of tournament:league/winter/finals",
    ),
    (
        "UPDATE stage_sources SET source_stage = 'Regular'",
        "`Regular` can't be the key of tournament:league/winter/playoffs",
    ),
    (
        "UPDATE stage_sources SET source_stage = 'nowhere'",
        "`playoffs` can't be the stage of tournament:league/winter",
    ),
    (
        "UPDATE stage_sources SET source_tournament = 'league', source_split = 'winter'",
        "`league` can't be the tournament of tournament:league/winter/playoffs",
    ),
    (
        "UPDATE stage_sources SET source_tournament = 'tournament:event', source_split = 'The Winter'",
        "`The Winter` can't be the key of tournament:league/winter/playoffs",
    ),
    (
        "PRAGMA ignore_check_constraints = ON; UPDATE stage_sources SET source_stage = NULL",
        "`nothing` can't be the source of teams of tournament:league/winter/playoffs",
    ),
    (
        "UPDATE next_season_sources SET source_tournament = 'league'",
        "`league` can't be the tournament of tournament:league",
    ),
    (
        "UPDATE next_season_sources SET source_stage = 'The Finals' WHERE place = 2",
        "`The Finals` can't be the key of tournament:league",
    ),
    (
        "UPDATE next_season_sources SET best = 0",
        "`0` can't be the best place of tournament:league",
    ),
    (
        "UPDATE next_season_sources SET worst = 65",
        "`65` can't be the worst place of tournament:league",
    ),
    (
        "UPDATE stage_sources SET best = 0",
        "`0` can't be the best place of tournament:league/winter/playoffs",
    ),
    (
        "UPDATE stage_sources SET worst = 65",
        "`65` can't be the worst place of tournament:league/winter/playoffs",
    ),
    (
        "DELETE FROM round_robin_days",
        "`nothing` can't be the days of the week of tournament:league/winter/regular",
    ),
    (
        "UPDATE round_robin_days SET weekday = 8 WHERE weekday = 7",
        "`8` can't be the day of the week of tournament:league/winter/regular",
    ),
    (
        "UPDATE round_robin_days SET weekday = 300 WHERE weekday = 7",
        "`300` can't be the day of the week of tournament:league/winter/regular",
    ),
    (
        "UPDATE round_robins SET starts = '2027-02-30'",
        "`2027-02-30` can't be the date of tournament:league/winter/regular",
    ),
    (
        "UPDATE round_robins SET matches_a_day = 0",
        "`0` can't be the number of matches in a day of tournament:league/winter/regular",
    ),
    (
        "UPDATE round_robins SET times = 0",
        "`0` can't be the number of meetings of tournament:league/winter/regular",
    ),
    (
        "UPDATE round_robins SET best_of = 2",
        "`2` can't be the length of a match of tournament:league/winter/regular",
    ),
    (
        "DELETE FROM bracket_matches",
        "`nothing` can't be the matches of tournament:league/winter/playoffs",
    ),
    (
        "UPDATE bracket_matches SET key = 'The First' WHERE key = 'first'",
        "`The First` can't be the key of tournament:league/winter/playoffs",
    ),
    (
        "UPDATE bracket_matches SET date = 'soon'",
        "`soon` can't be the date of tournament:league/winter/playoffs",
    ),
    (
        "UPDATE bracket_matches SET best_of = 9",
        "`9` can't be the length of a match of tournament:league/winter/playoffs",
    ),
    (
        "UPDATE bracket_matches SET first_side = 'seed:0'",
        "`seed:0` can't be the side of tournament:league/winter/playoffs",
    ),
    (
        "UPDATE bracket_matches SET second_side = 'first'",
        "`first` can't be the side of tournament:league/winter/playoffs",
    ),
    (
        "UPDATE bracket_places SET side = 'winner:The First'",
        "`winner:The First` can't be the side of tournament:league/winter/playoffs",
    ),
    (
        "UPDATE matches SET date = 'soon'",
        "`soon` can't be the date of tournament:league/winter",
    ),
    (
        "UPDATE matches SET best_of = 4",
        "`4` can't be the length of a match of tournament:league/winter",
    ),
    (
        "UPDATE matches SET first_team = 'us'",
        "`us` can't be the team of tournament:league/winter",
    ),
    (
        "UPDATE matches SET second_team = 'us'",
        "`us` can't be the team of tournament:league/winter",
    ),
    (
        "UPDATE matches SET first_games = 2, second_games = 2",
        "`2-2` can't be the score of a match of tournament:league/winter",
    ),
    (
        "UPDATE matches SET first_games = -1, second_games = 2",
        "`-1-2` can't be the score of a match of tournament:league/winter",
    ),
    (
        "UPDATE regions SET name = ''",
        "`` can't be the name of the region of a tournament",
    ),
    (
        "UPDATE tournaments SET id = 'event' WHERE id = 'tournament:event'",
        "`event` can't be the tournament of the save",
    ),
    (
        "UPDATE teams SET name = ''",
        "`` can't be the name of team:us",
    ),
    (
        "UPDATE teams SET tag = 'us'",
        "`us` can't be the tag of team:us",
    ),
    (
        "UPDATE teams SET region = 'brazil'",
        "`brazil` can't be the region of team:us",
    ),
    (
        "UPDATE moba_roles SET name = ''",
        "`` can't be the name of role:",
    ),
    (
        "UPDATE moba_roles SET place = 256",
        "`256` can't be the place of role:",
    ),
    (
        "UPDATE moba_roles SET laning = -1",
        "`a number` can't be the weight of a skill of role:",
    ),
    (
        "UPDATE moba_players SET kiting = 0",
        "`a number` can't be the skill of player:",
    ),
    (
        "UPDATE moba_players SET role = 'mid'",
        "`mid` can't be the role of player:",
    ),
    (
        "UPDATE players SET nickname = ' '",
        "` ` can't be the name of player:",
    ),
    (
        "UPDATE players SET full_name = '  '",
        "`  ` can't be the name of player:",
    ),
    (
        "UPDATE players SET born = '2006-02-30'",
        "`2006-02-30` can't be the birth date of player:",
    ),
    (
        "UPDATE players SET pronouns = 'it'",
        "`it` can't be the pronouns of player:",
    ),
    (
        "UPDATE players SET country = 'Brazil'",
        "`Brazil` can't be the country of player:",
    ),
    (
        "UPDATE player_languages SET level = 'bad'",
        "`bad` can't be the language level of player:",
    ),
    (
        "UPDATE player_languages SET language = upper(language)",
        "can't be the language of player:",
    ),
    (
        "UPDATE player_pictures SET format = 'gif'",
        "`gif` can't be the picture format of player:",
    ),
];

// spec: GAME-011
#[test]
fn a_value_that_the_game_never_writes_is_named() {
    let team = "team:us";
    for (change, detail) in WRONG {
        let (_home, file) = new_save();
        tamper(&file, change);
        let mut save = SaveFile::open(&file).unwrap();
        let team = team.parse().unwrap();
        let league = "tournament:league".parse().unwrap();
        let winter = Key::new("winter").unwrap();
        let problem = save
            .now()
            .map(drop)
            .and_then(|()| save.team(&team).map(drop))
            .and_then(|()| save.players_of(&team).map(drop))
            .and_then(|()| save.pictures_of(&team).map(drop))
            .and_then(|()| Ok(save.coach().map(drop)?))
            .and_then(|()| Ok(save.coach_picture().map(drop)?))
            .and_then(|()| save.tournament(&league).map(drop))
            .and_then(|()| save.matches(&league, &winter).map(drop))
            .and_then(|()| save.tournaments().map(drop));
        let problem = problem.unwrap_err();
        assert!(problem.detail.contains(detail), "{}", problem.detail);
    }
}

#[test]
fn a_team_that_is_not_in_the_save_is_an_error() {
    let (_home, file) = new_save();
    let mut save = SaveFile::open(&file).unwrap();
    let problem = save.team(&"team:nobody".parse().unwrap()).unwrap_err();
    assert_eq!(problem.detail, "can't use the save: Record not found");
}

/// These wait for the screens that will show them.
#[test]
fn a_save_keeps_what_no_screen_shows_yet() {
    let (_home, file) = new_save();
    let mut connection = SqliteConnection::establish(file.to_str().unwrap()).unwrap();
    for (query, kept) in [
        (
            "SELECT group_concat(id || ' ' || title || ' ' || version, ', ' ORDER BY place) FROM packages",
            "package:base A world 1.2.3, package:a_mod A world 1.2.3",
        ),
        (
            "SELECT id || ' ' || name FROM regions",
            "region:brazil Brazil",
        ),
        ("SELECT id FROM players WHERE team IS NULL", "player:d"),
    ] {
        let text: String = select(sql::<Text>(&format!("({query})")))
            .get_result(&mut connection)
            .unwrap();
        assert_eq!(text, kept);
    }
}
