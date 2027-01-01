// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The tables after the last migration.

mod games;

pub(crate) use games::{moba_game_players, moba_games};

diesel::table! {
    packages (place) {
        place -> Integer,
        id -> Text,
        title -> Text,
        version -> Text,
    }
}

diesel::table! {
    regions (id) {
        id -> Text,
        name -> Text,
    }
}

diesel::table! {
    teams (id) {
        id -> Text,
        name -> Text,
        tag -> Text,
        region -> Text,
        logo -> Nullable<Text>,
        colour -> Nullable<Text>,
    }
}

diesel::table! {
    word_genders (thing, language) {
        thing -> Text,
        language -> Text,
        gender -> Text,
    }
}

diesel::table! {
    tournaments (id) {
        id -> Text,
        name -> Text,
        full_name -> Nullable<Text>,
        region -> Nullable<Text>,
        logo -> Nullable<Text>,
    }
}

diesel::table! {
    tournament_teams (tournament, place) {
        tournament -> Text,
        place -> Integer,
        team -> Text,
    }
}

diesel::table! {
    splits (id) {
        id -> Integer,
        tournament -> Text,
        place -> Integer,
        key -> Text,
        name -> Text,
    }
}

diesel::table! {
    stages (id) {
        id -> Integer,
        split -> Integer,
        place -> Integer,
        key -> Text,
        name -> Text,
        kind -> Text,
    }
}

diesel::table! {
    stage_sources (stage, place) {
        stage -> Integer,
        place -> Integer,
        source -> Text,
        best -> Integer,
        worst -> Integer,
    }
}

diesel::table! {
    round_robins (stage) {
        stage -> Integer,
        starts -> Text,
        matches_a_day -> Integer,
        times -> Integer,
        best_of -> Integer,
    }
}

diesel::table! {
    round_robin_days (stage, weekday) {
        stage -> Integer,
        weekday -> Integer,
    }
}

diesel::table! {
    bracket_matches (stage, place) {
        stage -> Integer,
        place -> Integer,
        key -> Text,
        date -> Text,
        best_of -> Integer,
        first_side -> Text,
        second_side -> Text,
    }
}

diesel::table! {
    bracket_places (stage, place) {
        stage -> Integer,
        place -> Integer,
        side -> Text,
    }
}

diesel::table! {
    matches (id) {
        id -> Integer,
        stage -> Integer,
        season -> Integer,
        number -> Integer,
        date -> Text,
        best_of -> Integer,
        first_team -> Text,
        second_team -> Text,
        first_games -> Nullable<Integer>,
        second_games -> Nullable<Integer>,
    }
}

diesel::table! {
    backgrounds (id) {
        id -> Text,
        name -> Text,
        about -> Text,
    }
}

diesel::table! {
    background_effects (background, effect) {
        background -> Text,
        effect -> Text,
    }
}

diesel::table! {
    coach (id) {
        id -> Integer,
        name -> Text,
        pronouns -> Text,
        country -> Text,
        background -> Text,
    }
}

diesel::table! {
    coach_picture (id) {
        id -> Integer,
        drawn -> Nullable<Text>,
        format -> Nullable<Text>,
        bytes -> Nullable<Binary>,
    }
}

diesel::table! {
    stamp (id) {
        id -> Integer,
        career -> BigInt,
        seed -> BigInt,
        made -> BigInt,
        kind -> Text,
        name -> Nullable<Text>,
    }
}

diesel::table! {
    career (id) {
        id -> Integer,
        today -> Text,
        team -> Text,
    }
}

diesel::table! {
    players (id) {
        id -> Text,
        nickname -> Text,
        full_name -> Nullable<Text>,
        born -> Text,
        pronouns -> Text,
        country -> Text,
        team -> Nullable<Text>,
        morale -> Integer,
        trust -> Integer,
    }
}

diesel::table! {
    personalities (player) {
        player -> Text,
        ambition -> Integer,
        loyalty -> Integer,
        temper -> Integer,
        work_ethic -> Integer,
        ego -> Integer,
        sociability -> Integer,
    }
}

diesel::table! {
    talks (number) {
        number -> Integer,
        player -> Text,
        topic -> Text,
        rival -> Text,
        asked -> Text,
        ended -> Nullable<Text>,
        approach -> Nullable<Text>,
        outcome -> Nullable<Text>,
    }
}

diesel::table! {
    player_pictures (player) {
        player -> Text,
        format -> Text,
        bytes -> Binary,
    }
}

diesel::table! {
    player_languages (player, language) {
        player -> Text,
        language -> Text,
        level -> Text,
    }
}

/// A table with a column for each skill after its own.
macro_rules! skill_table {
    ($table:ident ($key:ident) { $($own:tt)* }) => {
        diesel::table! {
            $table ($key) {
                $($own)*
                mentality -> Integer,
                focus -> Integer,
                tilt_resistance -> Integer,
                communication -> Integer,
                laning -> Integer,
                farming -> Integer,
                reflexes -> Integer,
                accuracy -> Integer,
                kiting -> Integer,
                positioning -> Integer,
                improvisation -> Integer,
                support -> Integer,
                objective_control -> Integer,
                game_sense -> Integer,
            }
        }
    };
}

skill_table! {
    moba_roles (id) {
        id -> Text,
        name -> Text,
        place -> Integer,
    }
}

skill_table! {
    moba_players (player) {
        player -> Text,
        role -> Text,
    }
}

diesel::table! {
    portals (id) {
        id -> Text,
        name -> Text,
        logo -> Nullable<Text>,
    }
}

diesel::table! {
    scenes (id) {
        id -> Text,
        kind -> Nullable<Text>,
        event -> Nullable<Text>,
        drawing -> Text,
    }
}

diesel::table! {
    stories (id) {
        id -> Text,
        portal -> Text,
        event -> Nullable<Text>,
        harsh -> Bool,
    }
}

diesel::table! {
    story_texts (story, place) {
        story -> Text,
        place -> Integer,
        language -> Text,
        headline -> Text,
        summary -> Text,
    }
}

diesel::table! {
    story_paragraphs (story, text, place) {
        story -> Text,
        text -> Integer,
        place -> Integer,
        words -> Text,
    }
}

diesel::table! {
    articles (number) {
        number -> Integer,
        day -> Text,
        story -> Text,
        scene -> Nullable<Text>,
        tournament -> Nullable<Text>,
        winner -> Nullable<Text>,
        loser -> Nullable<Text>,
        won -> Nullable<Integer>,
        lost -> Nullable<Integer>,
        winner_second -> Nullable<Integer>,
        streak -> Nullable<Integer>,
    }
}

diesel::joinable!(tournaments -> regions (region));
diesel::allow_tables_to_appear_in_same_query!(tournaments, regions);
diesel::joinable!(stages -> splits (split));
diesel::joinable!(matches -> stages (stage));
diesel::allow_tables_to_appear_in_same_query!(splits, stages, matches);
diesel::joinable!(coach -> backgrounds (background));
diesel::joinable!(player_pictures -> players (player));
diesel::joinable!(player_languages -> players (player));
diesel::joinable!(moba_players -> players (player));
diesel::allow_tables_to_appear_in_same_query!(coach, backgrounds);
diesel::allow_tables_to_appear_in_same_query!(
    players,
    player_languages,
    player_pictures,
    moba_players
);
diesel::joinable!(articles -> stories (story));
diesel::allow_tables_to_appear_in_same_query!(articles, stories);
