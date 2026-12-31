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
    born TEXT NOT NULL,
    country TEXT NOT NULL,
    team TEXT REFERENCES teams (id)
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
