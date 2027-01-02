-- SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
--
-- SPDX-License-Identifier: GPL-3.0-or-later

-- The packages that New Game copied, in order.
CREATE TABLE packages (
    place INTEGER NOT NULL PRIMARY KEY,
    id TEXT NOT NULL UNIQUE,
    title TEXT NOT NULL,
    version TEXT NOT NULL
) STRICT;

CREATE TABLE regions (
    id TEXT NOT NULL PRIMARY KEY,
    name TEXT NOT NULL
) STRICT;

CREATE TABLE teams (
    id TEXT NOT NULL PRIMARY KEY,
    name TEXT NOT NULL,
    tag TEXT NOT NULL,
    region TEXT NOT NULL REFERENCES regions (id),
    logo TEXT,
    colour TEXT
) STRICT;

-- A league or an event. A region's league has one.
CREATE TABLE tournaments (
    id TEXT NOT NULL PRIMARY KEY,
    name TEXT NOT NULL,
    full_name TEXT,
    region TEXT REFERENCES regions (id),
    logo TEXT
) STRICT;

-- The gender of a name in a language, for the words around it. The thing is a
-- team or a tournament.
CREATE TABLE word_genders (
    thing TEXT NOT NULL,
    language TEXT NOT NULL,
    gender TEXT NOT NULL CHECK (gender IN ('masculine', 'feminine', 'neuter')),
    PRIMARY KEY (thing, language)
) STRICT;

-- The teams of a tournament in each season so far, in order. An event has none of
-- its own.
CREATE TABLE tournament_teams (
    tournament TEXT NOT NULL REFERENCES tournaments (id),
    season INTEGER NOT NULL,
    place INTEGER NOT NULL,
    team TEXT NOT NULL REFERENCES teams (id),
    PRIMARY KEY (tournament, season, place),
    UNIQUE (tournament, season, team)
) STRICT;

-- Who plays in the next season. The same teams play again in a tournament without
-- rows here. Without a stage, the places are those of the whole split.
CREATE TABLE next_season_sources (
    tournament TEXT NOT NULL REFERENCES tournaments (id),
    place INTEGER NOT NULL,
    source_tournament TEXT NOT NULL
        REFERENCES tournaments (id) DEFERRABLE INITIALLY DEFERRED,
    source_split TEXT NOT NULL,
    source_stage TEXT,
    best INTEGER NOT NULL,
    worst INTEGER NOT NULL,
    PRIMARY KEY (tournament, place)
) STRICT;

CREATE TABLE splits (
    id INTEGER NOT NULL PRIMARY KEY,
    tournament TEXT NOT NULL REFERENCES tournaments (id),
    place INTEGER NOT NULL,
    key TEXT NOT NULL,
    name TEXT NOT NULL,
    UNIQUE (tournament, key),
    UNIQUE (tournament, place)
) STRICT;

-- The kind is `round_robin` or `bracket`. Each has its own tables.
CREATE TABLE stages (
    id INTEGER NOT NULL PRIMARY KEY,
    split INTEGER NOT NULL REFERENCES splits (id),
    place INTEGER NOT NULL,
    key TEXT NOT NULL,
    name TEXT NOT NULL,
    kind TEXT NOT NULL,
    UNIQUE (split, key),
    UNIQUE (split, place)
) STRICT;

-- Where the teams of a stage come from. Every team of the tournament plays in a
-- stage without rows here. A source is an earlier stage of the same split, or a
-- split of any tournament and maybe one of its stages.
CREATE TABLE stage_sources (
    stage INTEGER NOT NULL REFERENCES stages (id),
    place INTEGER NOT NULL,
    source_tournament TEXT REFERENCES tournaments (id) DEFERRABLE INITIALLY DEFERRED,
    source_split TEXT,
    source_stage TEXT,
    best INTEGER NOT NULL,
    worst INTEGER NOT NULL,
    PRIMARY KEY (stage, place),
    CHECK ((source_tournament IS NULL) = (source_split IS NULL)),
    CHECK (source_split IS NOT NULL OR source_stage IS NOT NULL)
) STRICT;

CREATE TABLE round_robins (
    stage INTEGER NOT NULL PRIMARY KEY REFERENCES stages (id),
    starts TEXT NOT NULL,
    matches_a_day INTEGER NOT NULL,
    times INTEGER NOT NULL,
    best_of INTEGER NOT NULL
) STRICT;

-- Monday is 1.
CREATE TABLE round_robin_days (
    stage INTEGER NOT NULL REFERENCES round_robins (stage),
    weekday INTEGER NOT NULL,
    PRIMARY KEY (stage, weekday)
) STRICT;

-- The rules of a bracket. A side is `seed:1`, `winner:final` or `loser:final`.
CREATE TABLE bracket_matches (
    stage INTEGER NOT NULL REFERENCES stages (id),
    place INTEGER NOT NULL,
    key TEXT NOT NULL,
    date TEXT NOT NULL,
    best_of INTEGER NOT NULL,
    first_side TEXT NOT NULL,
    second_side TEXT NOT NULL,
    PRIMARY KEY (stage, place),
    UNIQUE (stage, key)
) STRICT;

CREATE TABLE bracket_places (
    stage INTEGER NOT NULL REFERENCES stages (id),
    place INTEGER NOT NULL,
    side TEXT NOT NULL,
    PRIMARY KEY (stage, place)
) STRICT;

-- Two teams that will play. A career's first season is 1, because later ones
-- repeat the same stages. The number is the place in the stage's order.
CREATE TABLE matches (
    id INTEGER NOT NULL PRIMARY KEY,
    stage INTEGER NOT NULL REFERENCES stages (id),
    season INTEGER NOT NULL,
    number INTEGER NOT NULL,
    date TEXT NOT NULL,
    best_of INTEGER NOT NULL,
    first_team TEXT NOT NULL REFERENCES teams (id),
    second_team TEXT NOT NULL REFERENCES teams (id),
    first_games INTEGER,
    second_games INTEGER,
    UNIQUE (stage, season, number),
    -- A match that isn't over has neither.
    CHECK ((first_games IS NULL) = (second_games IS NULL))
) STRICT;

-- What a coach can have done before.
CREATE TABLE backgrounds (
    id TEXT NOT NULL PRIMARY KEY,
    name TEXT NOT NULL,
    about TEXT NOT NULL
) STRICT;

-- What a background changes. Each effect has its own row.
CREATE TABLE background_effects (
    background TEXT NOT NULL REFERENCES backgrounds (id),
    effect TEXT NOT NULL,
    PRIMARY KEY (background, effect)
) STRICT;

-- The person that the user plays. It has one row.
CREATE TABLE coach (
    id INTEGER NOT NULL PRIMARY KEY CHECK (id = 1),
    name TEXT NOT NULL,
    pronouns TEXT NOT NULL,
    country TEXT NOT NULL,
    background TEXT NOT NULL REFERENCES backgrounds (id)
) STRICT;

-- The coach's face. It has one row: either the id of a picture that comes with
-- the game, or a whole picture that comes from the user.
CREATE TABLE coach_picture (
    id INTEGER NOT NULL PRIMARY KEY CHECK (id = 1),
    drawn TEXT,
    format TEXT,
    bytes BLOB,
    CHECK ((drawn IS NULL) = (bytes IS NOT NULL)),
    CHECK ((format IS NULL) = (bytes IS NULL))
) STRICT;

-- Which save this is. It has one row. Every save of a career has the same
-- career and seed. SQLite has no unsigned numbers, so these two can be
-- negative here. The time is in milliseconds since 1970. Only a save that the
-- user named has a name.
CREATE TABLE stamp (
    id INTEGER NOT NULL PRIMARY KEY CHECK (id = 1),
    career INTEGER NOT NULL,
    seed INTEGER NOT NULL,
    made INTEGER NOT NULL,
    kind TEXT NOT NULL,
    name TEXT,
    CHECK ((kind = 'named') = (name IS NOT NULL))
) STRICT;

-- Where the career is. It has one row. Each later season begins whole weeks after
-- the first one.
CREATE TABLE career (
    id INTEGER NOT NULL PRIMARY KEY CHECK (id = 1),
    first_season TEXT NOT NULL,
    today TEXT NOT NULL,
    team TEXT NOT NULL REFERENCES teams (id)
) STRICT;

-- A free agent has no team. Morale and trust in the coach go from 0 to 100.
CREATE TABLE players (
    id TEXT NOT NULL PRIMARY KEY,
    nickname TEXT NOT NULL,
    full_name TEXT,
    born TEXT NOT NULL,
    pronouns TEXT NOT NULL,
    country TEXT NOT NULL,
    team TEXT REFERENCES teams (id),
    morale INTEGER NOT NULL,
    trust INTEGER NOT NULL
) STRICT;

-- What each player is like in this career, from 1 to 99. Apart from `players`,
-- so a list of players doesn't read it.
CREATE TABLE personalities (
    player TEXT NOT NULL PRIMARY KEY REFERENCES players (id),
    ambition INTEGER NOT NULL,
    loyalty INTEGER NOT NULL,
    temper INTEGER NOT NULL,
    work_ethic INTEGER NOT NULL,
    ego INTEGER NOT NULL,
    sociability INTEGER NOT NULL
) STRICT;

-- The talks that players asked for, in order. The rival is the other team of
-- the last match.
CREATE TABLE talks (
    number INTEGER NOT NULL PRIMARY KEY,
    player TEXT NOT NULL REFERENCES players (id),
    topic TEXT NOT NULL,
    rival TEXT NOT NULL REFERENCES teams (id),
    asked TEXT NOT NULL,
    ended TEXT,
    approach TEXT,
    outcome TEXT,
    -- A talk that isn't over has neither. One that the coach never answered has
    -- no approach.
    CHECK ((ended IS NULL) = (outcome IS NULL)),
    CHECK (approach IS NULL OR outcome IS NOT NULL)
) STRICT;

-- Apart from `players`, so a list of players doesn't read them.
CREATE TABLE player_pictures (
    player TEXT NOT NULL PRIMARY KEY REFERENCES players (id),
    format TEXT NOT NULL,
    bytes BLOB NOT NULL
) STRICT;

-- What the news is made of. Each career has its own copy.
-- A portal without a region is for everyone.
CREATE TABLE portals (
    id TEXT NOT NULL PRIMARY KEY,
    name TEXT NOT NULL,
    logo TEXT,
    region TEXT REFERENCES regions (id)
) STRICT;

-- Facts are in one text as a package writes them, such as `Upset WinnerWon(3)`.
-- No query looks inside.
CREATE TABLE scenes (
    id TEXT NOT NULL PRIMARY KEY,
    kind TEXT NOT NULL,
    facts TEXT NOT NULL,
    drawing TEXT NOT NULL
) STRICT;

CREATE TABLE storylines (
    id TEXT NOT NULL PRIMARY KEY,
    size TEXT NOT NULL,
    facts TEXT NOT NULL
) STRICT;

-- A storyline takes the place of the other one when both fit.
CREATE TABLE storylines_before (
    storyline TEXT NOT NULL REFERENCES storylines (id),
    other TEXT NOT NULL REFERENCES storylines (id),
    PRIMARY KEY (storyline, other)
) STRICT;

-- One without a storyline and without facts is for any match.
CREATE TABLE excerpts (
    id TEXT NOT NULL PRIMARY KEY,
    portal TEXT NOT NULL REFERENCES portals (id),
    part TEXT NOT NULL,
    storyline TEXT REFERENCES storylines (id),
    facts TEXT NOT NULL,
    unless TEXT NOT NULL,
    side TEXT,
    harsh INTEGER NOT NULL CHECK (harsh IN (0, 1)),
    CHECK (storyline IS NULL OR facts = '')
) STRICT;

-- The first language of an excerpt is at place 1.
CREATE TABLE excerpt_texts (
    excerpt TEXT NOT NULL REFERENCES excerpts (id),
    place INTEGER NOT NULL,
    language TEXT NOT NULL,
    words TEXT NOT NULL,
    PRIMARY KEY (excerpt, place),
    UNIQUE (excerpt, language)
) STRICT;

-- What someone can say after an excerpt that introduces them.
CREATE TABLE quotes (
    id TEXT NOT NULL PRIMARY KEY,
    voice TEXT NOT NULL,
    nature TEXT,
    facts TEXT NOT NULL,
    unless TEXT NOT NULL
) STRICT;

-- The first language of a quote is at place 1.
CREATE TABLE quote_texts (
    quote TEXT NOT NULL REFERENCES quotes (id),
    place INTEGER NOT NULL,
    language TEXT NOT NULL,
    words TEXT NOT NULL,
    -- A few of the words for a title, if the quote has them.
    short TEXT,
    PRIMARY KEY (quote, place),
    UNIQUE (quote, language)
) STRICT;

CREATE TABLE stories (
    id TEXT NOT NULL PRIMARY KEY,
    portal TEXT NOT NULL REFERENCES portals (id)
) STRICT;

-- The first language of a story is at place 1.
CREATE TABLE story_texts (
    story TEXT NOT NULL REFERENCES stories (id),
    place INTEGER NOT NULL,
    language TEXT NOT NULL,
    headline TEXT NOT NULL,
    summary TEXT NOT NULL,
    PRIMARY KEY (story, place),
    UNIQUE (story, language)
) STRICT;

CREATE TABLE story_paragraphs (
    story TEXT NOT NULL,
    text INTEGER NOT NULL,
    place INTEGER NOT NULL,
    words TEXT NOT NULL,
    PRIMARY KEY (story, text, place),
    FOREIGN KEY (story, text) REFERENCES story_texts (story, place)
) STRICT;

-- Players who provoked a rival before a match.
CREATE TABLE taunts (
    id INTEGER NOT NULL PRIMARY KEY,
    of_match INTEGER NOT NULL REFERENCES matches (id),
    talker TEXT NOT NULL REFERENCES players (id),
    talker_team TEXT NOT NULL REFERENCES teams (id),
    rival TEXT NOT NULL REFERENCES players (id),
    rival_team TEXT NOT NULL REFERENCES teams (id),
    -- 1 when it was about the whole other team.
    about_team INTEGER NOT NULL CHECK (about_team IN (0, 1)),
    -- 1 when the match lists the talker's team second.
    talker_second INTEGER NOT NULL CHECK (talker_second IN (0, 1)),
    reaction TEXT NOT NULL,
    -- What the coach did about it, and when. A talk has its number too.
    response TEXT,
    responded TEXT,
    talk INTEGER REFERENCES talks (number),
    CHECK ((response IS NULL) = (responded IS NULL)),
    CHECK ((response IS 'talk') = (talk IS NOT NULL))
) STRICT;

-- What the portals wrote, in order. It is a satirical story, about a match, or
-- about a player who provokes a rival.
CREATE TABLE articles (
    number INTEGER NOT NULL PRIMARY KEY,
    day TEXT NOT NULL,
    portal TEXT NOT NULL REFERENCES portals (id),
    scene TEXT REFERENCES scenes (id),
    story TEXT REFERENCES stories (id),
    tournament TEXT REFERENCES tournaments (id),
    winner TEXT REFERENCES teams (id),
    loser TEXT REFERENCES teams (id),
    won INTEGER,
    lost INTEGER,
    -- 1 when the match lists the winner second.
    winner_second INTEGER,
    taunt INTEGER UNIQUE REFERENCES taunts (id),
    CHECK ((story IS NOT NULL) + (winner IS NOT NULL) + (taunt IS NOT NULL) = 1),
    CHECK ((winner IS NULL) = (tournament IS NULL)),
    CHECK ((winner IS NULL) = (loser IS NULL)),
    CHECK ((winner IS NULL) = (won IS NULL)),
    CHECK ((winner IS NULL) = (lost IS NULL)),
    CHECK ((winner IS NULL) = (winner_second IS NULL)),
    CHECK (winner_second IN (0, 1))
) STRICT;

-- The storylines that an article tells. The one that leads comes first.
CREATE TABLE article_storylines (
    article INTEGER NOT NULL REFERENCES articles (number),
    place INTEGER NOT NULL,
    storyline TEXT NOT NULL REFERENCES storylines (id),
    -- The team that the storyline is about, and how long its run was.
    team TEXT NOT NULL REFERENCES teams (id),
    run INTEGER,
    PRIMARY KEY (article, place),
    UNIQUE (article, storyline)
) STRICT;

-- The pieces of an article, in order.
CREATE TABLE article_excerpts (
    article INTEGER NOT NULL REFERENCES articles (number),
    place INTEGER NOT NULL,
    excerpt TEXT NOT NULL REFERENCES excerpts (id),
    -- Chooses between words that say the same.
    pick INTEGER NOT NULL,
    PRIMARY KEY (article, place)
) STRICT;

-- What the game filled in that day.
CREATE TABLE article_values (
    article INTEGER NOT NULL,
    place INTEGER NOT NULL,
    gap TEXT NOT NULL,
    kind TEXT NOT NULL,
    value TEXT NOT NULL,
    PRIMARY KEY (article, place, gap),
    FOREIGN KEY (article, place) REFERENCES article_excerpts (article, place)
) STRICT;

-- What someone said after an excerpt. Its values have who it was.
CREATE TABLE article_quotes (
    article INTEGER NOT NULL,
    place INTEGER NOT NULL,
    quote TEXT NOT NULL REFERENCES quotes (id),
    -- Chooses between words that say the same.
    pick INTEGER NOT NULL,
    PRIMARY KEY (article, place),
    FOREIGN KEY (article, place) REFERENCES article_excerpts (article, place)
) STRICT;

CREATE INDEX players_by_team ON players (team);

CREATE TABLE player_languages (
    player TEXT NOT NULL REFERENCES players (id),
    language TEXT NOT NULL,
    level TEXT NOT NULL,
    PRIMARY KEY (player, language)
) STRICT;

-- Each skill of a role has its weight.
CREATE TABLE moba_roles (
    id TEXT NOT NULL PRIMARY KEY,
    name TEXT NOT NULL,
    place INTEGER NOT NULL,
    mentality INTEGER NOT NULL,
    focus INTEGER NOT NULL,
    tilt_resistance INTEGER NOT NULL,
    communication INTEGER NOT NULL,
    laning INTEGER NOT NULL,
    farming INTEGER NOT NULL,
    reflexes INTEGER NOT NULL,
    accuracy INTEGER NOT NULL,
    kiting INTEGER NOT NULL,
    positioning INTEGER NOT NULL,
    improvisation INTEGER NOT NULL,
    support INTEGER NOT NULL,
    objective_control INTEGER NOT NULL,
    game_sense INTEGER NOT NULL
) STRICT;

CREATE TABLE moba_players (
    player TEXT NOT NULL PRIMARY KEY REFERENCES players (id),
    role TEXT NOT NULL REFERENCES moba_roles (id),
    mentality INTEGER NOT NULL,
    focus INTEGER NOT NULL,
    tilt_resistance INTEGER NOT NULL,
    communication INTEGER NOT NULL,
    laning INTEGER NOT NULL,
    farming INTEGER NOT NULL,
    reflexes INTEGER NOT NULL,
    accuracy INTEGER NOT NULL,
    kiting INTEGER NOT NULL,
    positioning INTEGER NOT NULL,
    improvisation INTEGER NOT NULL,
    support INTEGER NOT NULL,
    objective_control INTEGER NOT NULL,
    game_sense INTEGER NOT NULL
) STRICT;

-- What happened in each game of a match that was played.
CREATE TABLE moba_games (
    id INTEGER NOT NULL PRIMARY KEY,
    match INTEGER NOT NULL REFERENCES matches (id),
    number INTEGER NOT NULL,
    minutes INTEGER NOT NULL,
    first_won INTEGER NOT NULL,
    first_lead INTEGER,
    first_lead_minute INTEGER,
    second_lead INTEGER,
    second_lead_minute INTEGER,
    call_minute INTEGER,
    call_attempt TEXT,
    call_gold INTEGER,
    UNIQUE (match, number),
    CHECK (first_won IN (0, 1)),
    CHECK ((first_lead IS NULL) = (first_lead_minute IS NULL)),
    CHECK ((second_lead IS NULL) = (second_lead_minute IS NULL)),
    CHECK ((call_minute IS NULL) = (call_attempt IS NULL)),
    CHECK ((call_minute IS NULL) = (call_gold IS NULL))
) STRICT;

CREATE TABLE moba_game_players (
    game INTEGER NOT NULL REFERENCES moba_games (id),
    -- 1 for the team that the match lists second.
    in_second INTEGER NOT NULL,
    place INTEGER NOT NULL,
    player TEXT NOT NULL REFERENCES players (id),
    kills INTEGER NOT NULL,
    deaths INTEGER NOT NULL,
    assists INTEGER NOT NULL,
    multi_kill INTEGER,
    mark TEXT NOT NULL,
    PRIMARY KEY (game, in_second, place),
    CHECK (in_second IN (0, 1))
) STRICT;
