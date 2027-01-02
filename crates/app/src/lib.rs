// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Use cases, the ports they need, and the views that screens show.
//!
//! The desktop app and the CLI call this crate and add no rules (ADR 0001).

mod about;
mod articles;
mod bracket;
mod career;
mod characters;
mod draw;
mod feelings;
mod go_on;
mod image;
mod inbox;
mod news_fact;
mod newsroom;
mod offer;
mod own_match;
mod photo;
mod picture;
mod player_page;
mod problem;
mod random;
mod results;
mod round_robin;
mod save;
mod save_files;
mod saves;
mod settings;
mod squad;
mod start;
mod talks;
mod taunts;
#[cfg(test)]
mod test_world;
mod timeline;
mod tournament_page;
mod tournaments;
mod version;
mod words;
mod world;

pub use about::{About, about};
pub use articles::{
    ArticleAside, ArticleCard, ArticleFace, ArticleList, ArticlePage, ArticleParagraph,
    ArticlePlayer, ArticleResult, ArticleRivals, ArticleSide, NewsArchive, NextMeeting,
    PortalSummary, TalkAbout, TalkerAside, TargetAside, Word, article, article_pictures, articles,
};
pub use bracket::{
    BracketFact, BracketMatchView, BracketOutcome, BracketSide, BracketSource, BracketView,
    PartName, RoundName,
};
pub use career::{Career, OwnLeague, TeamSummary, career};
pub use characters::first_characters;
/// Part of [`Reason`], for those that explain it.
pub use domain::{BadStage, Key, Side};
pub use draw::{FIRST_SEASON, first_draws};
pub use go_on::{go_on, play_match};
pub use image::{Image, ImageFormat, Pictures, offered_pictures, squad_pictures};
pub use inbox::{Inbox, Message, MessageEnding, MessagePlayer, inbox};
pub use news_fact::NewsFact;
pub use newsroom::{
    AboutMatch, Article, ArticleContent, KeptArticle, MatchArticle, NewsChoices, TauntArticle,
    UsedExcerpt, UsedQuote, UsedStoryline, Value,
};
pub use offer::{
    BackgroundOffer, Effect, EffectOffer, HiddenOvr, NoWorld, Offer, OvrRange, PackageOffer,
    RegionOffer, StarterOffer, TeamOffer, offer,
};
pub use own_match::{
    AfterMatch, MatchRound, MatchSide, MatchToday, OwnMatch, Rival, matches_today, next_match,
    rival_pictures,
};
pub use photo::{BadPhoto, Measured, Part, Photo, cut_photo, measure, open_photo};
pub use picture::{ChosenPicture, CoachPicture};
pub use player_page::{
    Importance, MatchTotals, OwnPlayer, PlayerMatch, PlayerPage, Rating, SkillLine, SkillName,
    SpokenLanguage, Teammate, player_page, player_pictures,
};
pub use problem::{BadNews, BadPicture, Grammar, Place, Problem, Reason, Rule, ValueType};
pub use results::{DueMatch, GameRecords, MatchId, PlayedMatch};
pub use round_robin::{
    LeadsTo, MatchDayView, MatchView, MorePlaces, RoundRobinView, TableGroup, TableLine,
};
pub use save::{BrokenSave, KeptMatch, KeptTournament, Now, Save};
pub use save_files::{Imported, NotExported, NotImported, save_file_name};
pub use saves::{
    KeptSave, NotRenamed, SaveName, SaveSummary, SaveTitle, SavedCareer, SavedGame, SavedGames,
    SavedPackage, UnreadableSave, WorldPart, career_id, check_save, save_name, saved_games,
};
pub use settings::{
    BrokenSettings, NotSaved, OvrLook, Settings, SettingsAtStart, SettingsStore, ThemeChoice,
    Unreadable, settings_at_start,
};
pub use squad::{MoraleStep, RoleSummary, Squad, SquadPlayer, squad};
pub use start::{Careers, Choices, NotStarted, Pronouns, Start, start};
pub use talks::{Ending, KeptTalk, Talk, answer};
pub use taunts::{AboutTaunt, Action, KeptTaunt, Response, stand_by, talk_about};
pub use timeline::{NotMoved, Plan, Step, Timeline};
pub use tournament_page::{StageView, TournamentPage, tournament_page};
pub use tournaments::{Moment, SplitSummary, TournamentLine, TournamentSummary, tournaments};
pub use version::{NotAVersion, Version};
pub use words::{
    Approach, Description, LanguageLevel, Mark, Outcome, PlayerForm, Reaction, Stand, Topic,
    TrustStep,
};
pub use world::{
    GenreContent, News, PackageId, PackageInfo, PackageKind, Svg, World, WorldSource, WorldSummary,
    validate,
};
