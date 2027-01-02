// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The news: what it is made of, and the articles so far.

diesel::table! {
    portals (id) {
        id -> Text,
        name -> Text,
        logo -> Nullable<Text>,
        region -> Nullable<Text>,
    }
}

diesel::table! {
    scenes (id) {
        id -> Text,
        kind -> Text,
        facts -> Text,
        drawing -> Text,
    }
}

diesel::table! {
    storylines (id) {
        id -> Text,
        size -> Text,
        facts -> Text,
    }
}

diesel::table! {
    storylines_before (storyline, other) {
        storyline -> Text,
        other -> Text,
    }
}

diesel::table! {
    excerpts (id) {
        id -> Text,
        portal -> Text,
        part -> Text,
        storyline -> Nullable<Text>,
        facts -> Text,
        unless -> Text,
        side -> Nullable<Text>,
        harsh -> Bool,
    }
}

diesel::table! {
    excerpt_texts (excerpt, place) {
        excerpt -> Text,
        place -> Integer,
        language -> Text,
        words -> Text,
    }
}

diesel::table! {
    quotes (id) {
        id -> Text,
        voice -> Text,
        nature -> Nullable<Text>,
        facts -> Text,
        unless -> Text,
    }
}

diesel::table! {
    quote_texts (quote, place) {
        quote -> Text,
        place -> Integer,
        language -> Text,
        words -> Text,
        short -> Nullable<Text>,
    }
}

diesel::table! {
    stories (id) {
        id -> Text,
        portal -> Text,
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
        portal -> Text,
        scene -> Nullable<Text>,
        story -> Nullable<Text>,
        tournament -> Nullable<Text>,
        winner -> Nullable<Text>,
        loser -> Nullable<Text>,
        won -> Nullable<Integer>,
        lost -> Nullable<Integer>,
        winner_second -> Nullable<Integer>,
        taunt -> Nullable<Integer>,
    }
}

diesel::table! {
    taunts (id) {
        id -> Integer,
        of_match -> Integer,
        after_win -> Bool,
        talker -> Text,
        talker_team -> Text,
        rival -> Text,
        rival_team -> Text,
        about_team -> Bool,
        talker_second -> Bool,
        reaction -> Text,
        response -> Nullable<Text>,
        responded -> Nullable<Text>,
        talk -> Nullable<Integer>,
    }
}

diesel::joinable!(articles -> taunts (taunt));
diesel::allow_tables_to_appear_in_same_query!(articles, taunts);

diesel::table! {
    article_storylines (article, place) {
        article -> Integer,
        place -> Integer,
        storyline -> Text,
        team -> Text,
        run -> Nullable<Integer>,
    }
}

diesel::table! {
    article_excerpts (article, place) {
        article -> Integer,
        place -> Integer,
        excerpt -> Text,
        pick -> BigInt,
    }
}

diesel::table! {
    article_quotes (article, place) {
        article -> Integer,
        place -> Integer,
        quote -> Text,
        pick -> BigInt,
    }
}

diesel::table! {
    article_values (article, place, gap) {
        article -> Integer,
        place -> Integer,
        gap -> Text,
        kind -> Text,
        value -> Text,
    }
}
