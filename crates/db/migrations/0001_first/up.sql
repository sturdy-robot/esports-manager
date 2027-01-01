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
    logo TEXT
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

-- Where the career is. It has one row.
CREATE TABLE career (
    id INTEGER NOT NULL PRIMARY KEY CHECK (id = 1),
    today TEXT NOT NULL,
    team TEXT NOT NULL REFERENCES teams (id)
) STRICT;

-- A free agent has no team.
CREATE TABLE players (
    id TEXT NOT NULL PRIMARY KEY,
    nickname TEXT NOT NULL,
    full_name TEXT,
    born TEXT NOT NULL,
    pronouns TEXT NOT NULL,
    country TEXT NOT NULL,
    team TEXT REFERENCES teams (id)
) STRICT;

-- Apart from `players`, so a list of players doesn't read them.
CREATE TABLE player_pictures (
    player TEXT NOT NULL PRIMARY KEY REFERENCES players (id),
    format TEXT NOT NULL,
    bytes BLOB NOT NULL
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
