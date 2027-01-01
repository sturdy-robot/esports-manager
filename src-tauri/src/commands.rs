// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Each command calls one use case. No game rules live here (ADR 0001).

use app::{
    About, BadPhoto, BrokenSave, Career, Choices, MatchToday, NoWorld, NotMoved, NotSaved,
    NotStarted, Offer, OwnMatch, Part, Photo, Pictures, Settings, SettingsAtStart, SettingsStore,
    Squad, TournamentLine, TournamentPage,
};
use data_folder::DataFolder;
use db::Saves;
use tauri::State;

use crate::new_game::BaseWorld;

#[tauri::command]
pub(crate) const fn get_about() -> About {
    app::about()
}

/// Whether the game can close itself. On a phone, the system does that.
#[tauri::command]
pub(crate) const fn can_quit() -> bool {
    cfg!(desktop)
}

/// The career in progress, or nothing outside one.
#[tauri::command]
#[expect(
    clippy::needless_pass_by_value,
    reason = "Tauri passes its state by value"
)]
pub(crate) fn get_career(saves: State<'_, Saves>) -> Result<Option<Career>, BrokenSave> {
    saves.ask(app::career)
}

/// The user's own team, or nothing outside a career.
#[tauri::command]
#[expect(
    clippy::needless_pass_by_value,
    reason = "Tauri passes its state by value"
)]
pub(crate) fn get_squad(saves: State<'_, Saves>) -> Result<Option<Squad>, BrokenSave> {
    saves.ask(app::squad)
}

/// Every tournament, or nothing outside a career.
#[tauri::command]
#[expect(
    clippy::needless_pass_by_value,
    reason = "Tauri passes its state by value"
)]
pub(crate) fn get_tournaments(
    saves: State<'_, Saves>,
) -> Result<Option<Vec<TournamentLine>>, BrokenSave> {
    saves.ask(app::tournaments)
}

/// One tournament, or nothing if the career has none with this id. Without a
/// split, it shows the one in progress or the next one.
#[tauri::command]
#[expect(
    clippy::needless_pass_by_value,
    reason = "Tauri passes its arguments by value"
)]
pub(crate) fn get_tournament(
    saves: State<'_, Saves>,
    id: String,
    split: Option<String>,
) -> Result<Option<TournamentPage>, BrokenSave> {
    let page = saves.ask(|save| app::tournament_page(save, &id, split.as_deref()))?;
    Ok(page.flatten())
}

/// The next match of the user's team, if its calendar has one.
#[tauri::command]
#[expect(
    clippy::needless_pass_by_value,
    reason = "Tauri passes its state by value"
)]
pub(crate) fn get_next_match(saves: State<'_, Saves>) -> Result<Option<OwnMatch>, BrokenSave> {
    Ok(saves.ask(app::next_match)?.flatten())
}

/// Today's match of the user's team, if there is one.
#[tauri::command]
#[expect(
    clippy::needless_pass_by_value,
    reason = "Tauri passes its state by value"
)]
pub(crate) fn get_match_today(saves: State<'_, Saves>) -> Result<Option<MatchToday>, BrokenSave> {
    Ok(saves.ask(app::match_today)?.flatten())
}

/// The pictures of the players that the user's team meets today, or nothing
/// outside a career.
#[tauri::command]
#[expect(
    clippy::needless_pass_by_value,
    reason = "Tauri passes its state by value"
)]
pub(crate) fn get_rival_pictures(saves: State<'_, Saves>) -> Result<Option<Pictures>, BrokenSave> {
    saves.ask(app::rival_pictures)
}

/// Moves time forward to the next thing that needs the user.
// Each day writes a file, and `async` keeps the window alive.
#[tauri::command(async)]
#[expect(
    clippy::needless_pass_by_value,
    reason = "Tauri passes its state by value"
)]
pub(crate) fn go_on(saves: State<'_, Saves>) -> Result<(), NotMoved> {
    app::go_on(saves.inner())
}

/// Plays today's match of the user's team, and the others of the day.
#[tauri::command(async)]
#[expect(
    clippy::needless_pass_by_value,
    reason = "Tauri passes its state by value"
)]
pub(crate) fn play_match(saves: State<'_, Saves>) -> Result<(), NotMoved> {
    app::play_match(saves.inner())
}

/// The pictures of the user's own players, or nothing outside a career.
#[tauri::command]
#[expect(
    clippy::needless_pass_by_value,
    reason = "Tauri passes its state by value"
)]
pub(crate) fn get_squad_pictures(saves: State<'_, Saves>) -> Result<Option<Pictures>, BrokenSave> {
    saves.ask(app::squad_pictures)
}

/// The pictures of a team that New Game shows. They come one team at a time,
/// because a world can have hundreds.
#[tauri::command]
#[expect(
    clippy::needless_pass_by_value,
    reason = "Tauri passes its arguments by value"
)]
pub(crate) fn get_offered_pictures(
    world: State<'_, BaseWorld>,
    team: String,
) -> Result<Pictures, NoWorld> {
    Ok(app::offered_pictures(&world.load()?, &team))
}

/// Everything that New Game shows.
#[tauri::command]
#[expect(
    clippy::needless_pass_by_value,
    reason = "Tauri passes its state by value"
)]
pub(crate) fn get_offer(world: State<'_, BaseWorld>) -> Result<Offer, NoWorld> {
    Ok(app::offer(&world.load()?))
}

/// Opens a picture of the user's own, in base64. The page reads the file, so
/// the game never needs to know where it is.
// A large photo takes about a second, and `async` keeps the window alive.
#[tauri::command(async)]
#[expect(
    clippy::needless_pass_by_value,
    reason = "Tauri passes its arguments by value"
)]
pub(crate) fn open_photo(file: String) -> Result<Photo, BadPhoto> {
    app::open_photo(&file)
}

/// Cuts a part out of the same file, and returns the address of a new picture.
#[tauri::command(async)]
#[expect(
    clippy::needless_pass_by_value,
    reason = "Tauri passes its arguments by value"
)]
pub(crate) fn cut_photo(file: String, part: Part) -> Result<String, BadPhoto> {
    app::cut_photo(&file, part)
}

/// Starts a career and makes it the one in progress.
#[tauri::command]
#[expect(
    clippy::needless_pass_by_value,
    reason = "Tauri passes its state by value"
)]
pub(crate) fn start_career(
    world: State<'_, BaseWorld>,
    saves: State<'_, Saves>,
    choices: Choices,
) -> Result<(), NotStarted> {
    app::start(&world.load()?, &choices, saves.inner())
}

/// The user's settings, and whether their file was broken.
#[tauri::command]
#[expect(
    clippy::needless_pass_by_value,
    reason = "Tauri passes its state by value"
)]
pub(crate) fn get_settings(data: State<'_, DataFolder>) -> SettingsAtStart {
    app::settings_at_start(data.inner())
}

/// Keeps the user's settings.
#[tauri::command]
#[expect(
    clippy::needless_pass_by_value,
    reason = "Tauri passes its state by value"
)]
pub(crate) fn save_settings(
    data: State<'_, DataFolder>,
    settings: Settings,
) -> Result<(), NotSaved> {
    data.save(settings)
}

#[cfg(test)]
pub(crate) mod tests {
    use std::fs;
    use std::path::Path;

    use app::{Choices, ChosenPicture, CoachPicture, NotStarted, Part, Start, ThemeChoice};
    use base64::Engine;
    use base64::engine::general_purpose::STANDARD;
    use data_folder::DataFolder;
    use db::Saves;
    use tauri::test::MockRuntime;
    use tauri::{App, Manager};

    use crate::new_game::{BaseWorld, stamp};

    pub(crate) fn choices(team: &str) -> Choices {
        Choices {
            team: team.to_owned(),
            start: Start::Roster,
            background: "background:analyst".to_owned(),
            picture: ChosenPicture::Drawn("picture:silhouette_1".to_owned()),
            pronouns: app::Pronouns::She,
            country: "BR".to_owned(),
            name: "Rafa Moraes".to_owned(),
        }
    }

    /// The game with its saves in `home` and its world in `world`.
    pub(crate) fn app_in(home: &Path, world: &'static str) -> App<MockRuntime> {
        let app = tauri::test::mock_app();
        app.manage(BaseWorld::at(world));
        app.manage(Saves::resume(home.to_owned(), stamp));
        app
    }

    /// spec: GAME-006
    #[test]
    fn a_career_goes_on_after_a_restart() {
        let home = tempfile::tempdir().unwrap();
        let app = app_in(home.path(), "../content/base");
        assert_eq!(super::get_career(app.state()), Ok(None));
        assert_eq!(super::get_squad(app.state()), Ok(None));
        assert_eq!(super::get_squad_pictures(app.state()), Ok(None));

        let offer = super::get_offer(app.state()).unwrap();
        let team = &offer.regions.first().unwrap().teams.first().unwrap().team;
        super::start_career(app.state(), app.state(), choices(&team.id)).unwrap();

        let restarted = tauri::test::mock_app();
        restarted.manage(Saves::resume(home.path().to_owned(), stamp));
        for app in [app, restarted] {
            let career = super::get_career(app.state()).unwrap().unwrap();
            assert_eq!(career.team.id, team.id);
            assert_eq!(career.today, offer.roster_start);
            let squad = super::get_squad(app.state()).unwrap().unwrap();
            assert_eq!(squad.starters.len(), 5);
        }
    }

    // spec: COMP-005
    #[test]
    fn a_new_career_has_a_league_with_a_calendar() {
        let home = tempfile::tempdir().unwrap();
        let app = app_in(home.path(), "../content/base");
        let page = |split: Option<&str>| {
            let split = split.map(ToOwned::to_owned);
            super::get_tournament(app.state(), "tournament:cbloko".to_owned(), split).unwrap()
        };
        assert_eq!(super::get_tournaments(app.state()), Ok(None));
        assert_eq!(page(None), None);

        super::start_career(app.state(), app.state(), choices("team:furada")).unwrap();
        let lines = super::get_tournaments(app.state()).unwrap().unwrap();
        assert!(lines.iter().all(|line| line.is_yours && line.teams == 8));
        let cup = page(None).unwrap();
        assert_eq!(cup.split, lines[0].split.key);
        let regular = cup.stages[0].round_robin.as_ref().unwrap();
        // The best four go to the playoffs, and the others to the play-in.
        let groups: Vec<(usize, u32)> = regular
            .table
            .iter()
            .map(|group| (group.lines.len(), group.leads_to.as_ref().unwrap().skip))
            .collect();
        assert_eq!(groups, [(4, 2), (4, 0)]);
        let matches: usize = regular.days.iter().map(|day| day.matches.len()).sum();
        assert_eq!((regular.days.len(), matches), (7, 28));
        assert_eq!(page(Some("split_2")).unwrap().split, "split_2");
    }

    // spec: LOOP-001
    // spec: MTCH-007
    #[test]
    fn a_new_career_reaches_its_first_match_and_plays_it() {
        let home = tempfile::tempdir().unwrap();
        let app = app_in(home.path(), "../content/base");
        assert_eq!(super::go_on(app.state()), Ok(()));
        assert_eq!(super::get_next_match(app.state()), Ok(None));
        assert_eq!(super::get_match_today(app.state()), Ok(None));
        assert_eq!(super::get_rival_pictures(app.state()), Ok(None));
        let start = Choices {
            start: Start::Season,
            ..choices("team:maen")
        };
        super::start_career(app.state(), app.state(), start).unwrap();
        let next = super::get_next_match(app.state()).unwrap().unwrap();
        assert_eq!(super::get_match_today(app.state()), Ok(None));

        super::go_on(app.state()).unwrap();
        let career = super::get_career(app.state()).unwrap().unwrap();
        assert_eq!(
            (career.today, career.has_match_today),
            (next.day.clone(), true)
        );
        let today = super::get_match_today(app.state()).unwrap().unwrap();
        assert_eq!((&today.game, today.rivals.len()), (&next, 5));
        let pictures = super::get_rival_pictures(app.state()).unwrap().unwrap();
        assert!(
            today
                .rivals
                .iter()
                .all(|one| pictures.contains_key(&one.id))
        );

        super::play_match(app.state()).unwrap();
        let career = super::get_career(app.state()).unwrap().unwrap();
        assert!(!career.has_match_today && career.league.unwrap().place.is_some());
        let over = super::get_match_today(app.state()).unwrap().unwrap();
        assert!(over.game.score.is_some());
        let next = super::get_next_match(app.state()).unwrap().unwrap();
        assert_ne!(next.day, over.game.day);
    }

    /// spec: PLYR-013
    #[test]
    fn a_player_keeps_their_picture_in_a_career() {
        let home = tempfile::tempdir().unwrap();
        let app = app_in(home.path(), "../content/base");
        let offered = super::get_offered_pictures(app.state(), "team:furada".to_owned()).unwrap();
        // Every player of the base world has a picture.
        assert_eq!(offered.len(), 5);
        super::start_career(app.state(), app.state(), choices("team:furada")).unwrap();
        let kept = super::get_squad_pictures(app.state()).unwrap();
        assert_eq!(kept, Some(offered));
    }

    // spec: GAME-012
    #[test]
    fn the_users_own_picture_goes_from_a_file_to_a_save() {
        let home = tempfile::tempdir().unwrap();
        let app = app_in(home.path(), "../content/base");
        let file = STANDARD.encode(fs::read("../src/assets/coaches/coach_1.webp").unwrap());
        let photo = super::open_photo(file.clone()).unwrap();
        assert_eq!((photo.width, photo.height), (512, 512));
        let part = Part {
            left: 100,
            top: 50,
            side: 300,
        };
        let cut = super::cut_photo(file, part).unwrap();
        let mut choices = choices("team:furada");
        choices.picture = ChosenPicture::Own(cut);
        super::start_career(app.state(), app.state(), choices).unwrap();
        let saves = app.state::<Saves>();
        let kept = saves.ask(|save| Ok(save.coach_picture()?)).unwrap();
        let Some(CoachPicture::Own(image)) = kept else {
            panic!("the save has {kept:?}");
        };
        let measured = app::measure(&image.bytes).unwrap();
        assert_eq!((measured.width, measured.height), (300, 300));
    }

    /// Without its file, a picture would show as a silhouette.
    #[test]
    fn every_drawn_picture_on_offer_has_its_file() {
        let app = tauri::test::mock_app();
        app.manage(BaseWorld::at("../content/base"));
        let offer = super::get_offer(app.state()).unwrap();
        let mut drawn: Vec<String> = offer
            .pictures
            .iter()
            .filter_map(|id| id.strip_prefix("picture:coach_"))
            .map(|number| format!("coach_{number}.webp"))
            .collect();
        drawn.sort();
        let mut files: Vec<String> = fs::read_dir("../src/assets/coaches")
            .unwrap()
            .map(|file| file.unwrap().file_name().into_string().unwrap())
            .collect();
        files.sort();
        assert_eq!(drawn, files);
    }

    #[test]
    fn a_missing_world_only_stops_new_game() {
        let home = tempfile::tempdir().unwrap();
        let app = app_in(home.path(), "nowhere");
        assert!(super::get_offer(app.state()).is_err());
        let result = super::start_career(app.state(), app.state(), choices("team:furada"));
        assert_eq!(result, Err(NotStarted::NoWorld));
        assert_eq!(super::get_career(app.state()), Ok(None));
    }

    #[test]
    fn the_settings_commands_use_the_data_folder() {
        let home = tempfile::tempdir().unwrap();
        let app = tauri::test::mock_app();
        app.manage(DataFolder::at(home.path()).unwrap());
        let mut settings = super::get_settings(app.state()).settings;
        assert_eq!(settings.theme, ThemeChoice::System);
        settings.theme = ThemeChoice::Dark;
        super::save_settings(app.state(), settings).unwrap();
        let settings = super::get_settings(app.state()).settings;
        assert_eq!(settings.theme, ThemeChoice::Dark);
    }

    #[test]
    fn a_computer_can_quit_the_game() {
        assert!(super::can_quit());
    }

    #[test]
    fn get_about_returns_the_use_cases_answer() {
        assert_eq!(super::get_about(), app::about());
    }
}
