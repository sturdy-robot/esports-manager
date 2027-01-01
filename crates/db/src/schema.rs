// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The tables after the last migration.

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
