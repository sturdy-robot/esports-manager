// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What happened in the games of a MOBA.

diesel::table! {
    moba_games (id) {
        id -> Integer,
        #[sql_name = "match"]
        of_match -> Integer,
        number -> Integer,
        minutes -> Integer,
        first_won -> Integer,
        first_lead -> Nullable<Integer>,
        first_lead_minute -> Nullable<Integer>,
        second_lead -> Nullable<Integer>,
        second_lead_minute -> Nullable<Integer>,
        call_minute -> Nullable<Integer>,
        call_attempt -> Nullable<Text>,
        call_gold -> Nullable<Integer>,
    }
}

diesel::table! {
    moba_game_players (game, in_second, place) {
        game -> Integer,
        in_second -> Integer,
        place -> Integer,
        player -> Text,
        kills -> Integer,
        deaths -> Integer,
        assists -> Integer,
        multi_kill -> Nullable<Integer>,
        mark -> Text,
    }
}

diesel::joinable!(moba_game_players -> moba_games (game));
diesel::allow_tables_to_appear_in_same_query!(moba_games, moba_game_players);
