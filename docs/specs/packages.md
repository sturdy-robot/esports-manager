<!--
SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>

SPDX-License-Identifier: GPL-3.0-or-later
-->

# Packages

- **Prefix:** `PKGE`
- **Status:** Accepted

## Summary

How the files of a world are laid out, and what the game says when one of them is wrong. [ADR 0003](../adr/0003-packages.md) says why packages exist and why they are written in RON. The [World Editor](world-editor.md) writes the same files.

## Rules

### Files

- A package is a folder with a `manifest.ron`. Every other `.ron` file in it, at any depth, holds things:

  ```ron
  // jacare.ron
  (
    teams: {
      "team:jacare": (name: "Jacaré Esports", tag: "JAC"),
    },
    players: {
      "player:pavio": (nickname: "Pavio", team: "team:jacare", ...),
      "player:cipo": (nickname: "Cipó", team: "team:jacare", ...),
    },
  )
  ```

- **A file says what it holds, so its name and folder don't matter.** One file can have a single player, a team with its players, or a whole world. Each kind of thing has its own list, and a file only has the lists it uses.
- **An id is written the same way everywhere:** its kind, a colon and a name, such as `team:jacare`. The name has only lowercase letters without accents, digits and `_`.
- An id is in a package only once. The game reports the second one and names the file that has the first.
- A misspelled list, such as `player` instead of `players`, is a problem. If the game ignored it, those players would vanish without a word.
- For the same reason, a file that isn't `.ron` or a kind of picture named below is a problem. `README.md`, names that start with `LICENSE` and names that start with a dot are allowed, and the game doesn't look inside those folders.
- **A team's logo is an SVG file of the same package,** written as its path from the package's folder: `logo: "teams/jacare.svg"`. A logo can't be over 100 KB, because every save keeps a copy. A file that isn't an SVG picture is a problem.
- **A person's picture is a PNG, JPEG, WebP or SVG file of the same package.** It is square, at most 512 × 512 pixels and 100 KB, for the same reason as a logo. The game reports a picture that breaks this and doesn't change the modder's file.
- **A portal's logo follows the rules of a team's logo.**
- **A scene is an SVG file of at most 100 KB, twice as wide as it is high.** It writes its two team colours as `var(--a)` and `var(--b)`, and the game fills them in. `var(--a)` is the winner's, on the left. The game mirrors the drawing when the winner is on the right, so it has to look right both ways. The other colours are its own. Its middle stays dark and calm, because logos and a score go on top of it, and it has no words.
- What is in the file says its kind, not its name. An SVG has no size in pixels, so the game only checks that it isn't over 100 KB, and shows its middle if it isn't square.
- The World Editor shrinks a larger picture when the user adds it, in the same way as [the coach's own](new-game.md#the-coachs-picture).
- The game shows a logo or an SVG picture as an image, so one from a mod can't run scripts or load anything.
- The World Editor puts new things in a folder for each kind, such as `teams` and `players`. It keeps the others in the file where it found them.

### Manifest

- It has the package's id, title, version, authors, licence and genre, the version of the format, and the packages it needs.
- **A version is three numbers,** such as `1.2.0`, so the game can tell which of two is newer.
- **A package says the oldest version it accepts of each package it needs,** as in `needs: {"package:base": "1.2.0"}`. The game refuses the world if a needed package is missing, older, or comes later.
- **It can say when a career starts,** as in `start: (season: "2027-01-04", roster: "2026-11-16")`. The roster date comes first. The [New Game spec](new-game.md#starting) says what each one is for.
- The format is version 1. The game refuses a version it doesn't know, and doesn't report anything else about that package.

### Several packages

- A world is one or more packages, in order.
- A thing with a new id is added. **A thing with the id of an earlier package replaces all of it.** A mod that moves a player to another team has the whole player, and the World Editor can copy it.
- **The last package with start dates decides them,** so a mod with an older season brings its own year. A mod without dates keeps those before it.
- A world needs start dates and at least one background, because a career can't begin without them.
- The cost is that a mod keeps its old copy when the base game later improves the same player. Changing only one field can come later, and packages written before that will still work.

### Problems

- The game checks every file and lists all the files with problems, not only the first.
- A problem has the file, the line and column, the field, and what to write instead, in the user's language.
- Each thing shows its first mistake, even when the same file has others with mistakes.
- A mistake in the punctuation, such as a missing comma, hides the rest of that file. The game then doesn't report ids that nothing has, because they may be in the hidden part.
- A world with a problem can't be played.

### Ownership

`packages` reads the files and finds the problems. `domain` and `moba` decide which values are valid. `app` has the use case that the CLI and the World Editor call.

## Moddable data

This version reads regions, teams, players, roles, backgrounds, tournaments, portals, scenes, storylines, excerpts and stories. Points, teams from other tournaments and next season's teams come with the events that need them. [Champions](#champions), the [map](#map), [patches](#patches), [strategies](#strategies) and translations come next, each with what uses it.

- **Region:** its name. New Game groups the teams by region.
- **Team:** name, a tag of two to four capital letters or digits, its region, a main colour such as `"#e5203a"`, and a logo if it has one. News scenes use the colour, and a team without one gets grey. `gender` says how texts refer to the name in each language that needs it. See [below](#words-that-follow-a-name). A square logo looks best. It must read well at 24 pixels, on dark and on light.
- **Portal:** its name, logo, the kinds of news it writes, and its region. Without a region it is worldwide.
- **Scene:** its picture, the kind of news it is for, and in `when` the [facts](storylines.md#facts) that it needs if it is only for some matches, such as `when: [Upset]`. The kinds are in the [news spec](news.md#articles).
- **Excerpt:** its portal, its part of an article, when it fits, and its text in each language. See [below](#excerpts).
- **Story:** its portal and its text in each language. See [below](#stories).
- **Player:** nickname, a full name if they have one (`full_name: "Rafael Moraes"`), birth date (`"2006-03-14"`), a picture if they have one (`"players/pavio.webp"`), how people refer to them (`She`, `He` or `They`), country (`"BR"`, or `"GB-ENG"` for England), languages with a level (`"pt": Native`), team, role and skills. The levels are VeryBasic, Basic, Good, Fluent and Native. A player with no team is a free agent. A player whose file has no `pronouns` gets They. The personality is optional: `personality: (ambition: 80, loyalty: 50, temper: 30, work_ethic: 65, ego: 50, sociability: 40)`, where each value goes from 1 to 99. Without it, each career draws its own. The base package never sets it, because it would say something about a real person.
- **Role:** its name, its place in the line-up, and the weight of each skill in the OVR. A skill without a weight doesn't count.
- **Background:** its name, and what it means for a new coach in one line of up to 160 characters. `effects` lists what it changes, from the ones that the game knows. Pluses are `CloseRivalRanges`, `CloseSoloQueueRanges`, `MoreTrust`, `BetterFirstTalks`, `BetterTeamTalks`, `PatientBoard`, `GainFans`. Minuses are `LessTrust`, `LessTrustFromVeterans`, `FewerOffers`, `HarsherNews`, `ImpatientBoard`, `LoseFans`. A mod can't set how strong an effect is.
- **Tournament:** name, an optional full name, a `gender` and a logo that follow the rules of a team's, a region if it is a league, its teams, and its splits. See [below](#tournaments).
- The game has its own icon and translated name for top, jungle, mid, bot and support, and shows those even when a mod changes one of these roles. Any other role shows the name from its package, with a general icon. Package translations will change this.
- The same goes for the regions Brazil, China, Europe, Korea and North America, and for the seven backgrounds of the base world.

### Tournaments

The [competitions spec](competitions.md#who-plays-where) has the rules. The start of the base world's league:

```ron
tournaments: {
  "tournament:cbloko": (
    name: "CBLOKO",
    logo: "tournaments/cbloko.svg",
    region: "region:brazil",
    teams: ["team:furada", "team:lowd", ...],
    splits: {
      "cup": (
        name: "CBLOKO Cup",
        stages: {
          "regular": RoundRobin(
            name: "Regular season",
            starts: "2027-01-16", days: [Saturday, Sunday], matches_a_day: 4,
            times: 1, best_of: 1,
          ),
          "play_in": Bracket(
            name: "Play-in",
            teams: [Places(stage: "regular", from: 5, to: 8)],
            matches: {
              "first": (date: "2027-02-07", best_of: 3, sides: (Seed(1), Seed(2))),
              "second": (date: "2027-02-07", best_of: 3, sides: (Seed(3), Seed(4))),
              "last": (date: "2027-02-10", best_of: 5, sides: (Loser("first"), Winner("second"))),
            },
            ranking: [Winner("first"), Winner("last"), Loser("last"), Loser("second")],
          ),
          ...
        },
      ),
      ...
    },
  ),
}
```

- Splits, stages and matches are in the order of the file, and a stage can only take teams from an earlier one.
- A source in another tournament names it: `Places(tournament: "tournament:cbloko", split: "cup", from: 1, to: 1)`. Without `stage`, it means the final places of the split.
- A tournament can have its own [draft rules](draft.md#format): `draft: (bans: 5, fearless: true, first_selection: true)`. Without them, the rules are those of 2026.
- Promotion is a list for the next season: `next_season: [Places(split: "split_2", from: 1, to: 7), Places(tournament: "tournament:desafinante", split: "split_2", from: 1, to: 1)]`.

### Champions

The [draft spec](draft.md#champions) says what a champion is. Every champion has a class, which says what its champions are good at, from 1 to 5.

```ron
classes: {
  "class:tank": (
    name: {"en": "Tank", "pt-BR": "Tanque"},
    icon: Shield,
    strengths: (damage: 1, toughness: 5, engage: 5, poke: 1, peel: 4, mobility: 2, waveclear: 2),
    beats: ["class:assassin"],
  ),
}
```

```ron
champions: {
  "champion:pedregulho": (
    name: {"en": "Boulder", "pt-BR": "Pedregulho"},
    picture: "champions/pedregulho.webp",
    class: "class:tank",
    roles: ["role:top", "role:support"],
    ovr: 82,
    early: 2, mid: 4, late: 3,
    // Only what differs from its class.
    strengths: (mobility: 4),
  ),
}
```

- `beats` lists the classes that this one is good against.
- `early`, `mid` and `late` go from 1 to 5.
- `strengths` has only what differs from the class.
- A package doesn't write a champion's tier, because it comes from the OVR. It doesn't write matchups either, because they come from the strengths and the classes.

A player's file says which champions the player already knows, in [tiers](players.md#champions-and-roles). Everything else is Novice.

```ron
champions: {
  "champion:pedregulho": Signature,
  "champion:lamparina": Expert,
},
```

The boost of each tier in percent, the experience it needs, and the lowest OVR of each champion tier are data too. Everything below C is D.

```ron
mastery: (
  // The boost in percent, and the experience each tier needs.
  tiers: [(Novice, 0, 0), (Practiced, 4, 100), (Proficient, 9, 300), (Expert, 15, 700), (Master, 22, 1500), (Signature, 30, 3100)],
),
champion_tiers: (s: 88, a: 84, b: 80, c: 75),
```

### Map

A world has one base map, the one on the day a career starts. [Patches](#patches) change it from then on. A mod for an older season replaces it.

```ron
map: (
  lanes: 3,
  towers_per_lane: 3,
  waves: (first: "0:30", every: "0:30"),
  jungle: (first: "0:55", again_after: "2:15", gold: 100),
  objectives: {
    "objective:dragon": (
      name: {"en": "Dragon", "pt-BR": "Dragão"},
      place: BottomRiver,
      first: "5:00", again_after: "5:00",
      gives: [Gold(25), Strength(percent: 2)],
      // After the fourth one of a team.
      at: {4: [Strength(percent: 8)]},
    ),
    "objective:baron": (
      name: {"en": "Baron", "pt-BR": "Barão"},
      place: TopRiver,
      first: "20:00", again_after: "6:00",
      gives: [Gold(300), Siege(for: "3:00")],
    ),
  },
  sides: (stronger: Blue, equal_teams_win: 52),
),
```

- `first` and `again_after` are times in a game. An objective can also have `until: "19:30"`, for one that leaves before another arrives in the same place.
- `gives` is what a team gets each time. Gold and experience are for each of its players. `at` adds something once a team has taken that many.
- What something gives comes from a fixed list: gold, experience, strength, or help with taking towers. A package can combine them. A new kind needs new code.
- `sides` has the side with the advantage, and how many games out of 100 it wins between equal teams.
- A map without `"objective:baron"` is a game without Baron. No rule of the game depends on a certain objective.

### Patches

The [patch spec](patches.md#patches-from-a-package) has the rules. A patch has a date, and only what changes.

```ron
patches: {
  "patch:27_9": (
    name: "27.9",
    date: "2027-05-05",
    map: (
      objectives: {
        "objective:beetles": Add(
          name: {"en": "Beetles", "pt-BR": "Besouros"},
          place: TopRiver,
          first: "6:00", until: "14:00",
          gives: [Siege(for: "1:00")],
        ),
        "objective:dragon": Change(first: "5:30"),
        "objective:baron": Remove,
      },
      sides: (equal_teams_win: 53),
    ),
    champions: {"champion:pedregulho": -3},
  ),
},
```

- `Add` has everything that an objective of the base map has. `Change` has only what is different, and `Remove` takes the objective out.
- A champion's number is added to its OVR.

### Strategies

```ron
strategies: {
  "strategy:early_lanes": (
    name: {"en": "Win the early lanes", "pt-BR": "Ganhar as rotas cedo"},
    // From -2 to 2, compared with a team without a plan.
    choices: (fights: 1, objectives: -1, towers: 1, farming: 0, help: {"role:top": 1}),
    suits: ["class:fighter", "class:assassin"],
    strongest: Early,
  ),
}
```

- `choices` says what players tend to do. `help` names the roles that get more or less of it.
- `suits` lists the classes that it works best with, and `strongest` is `Early`, `Mid` or `Late`.

### Excerpts

The [news spec](news.md#how-an-article-is-put-together) says how the game puts them together, and the [storylines spec](storylines.md) has every fact.

```ron
excerpts: {
  "excerpt:menos_result_3": (
    portal: "portal:menos",
    part: Result,
    text: {
      "en": "{$winner} beat {$loser} {$score} in {$league}.",
      "pt-BR": "{O|A $winner} ganhou {do|da $loser} por {$score} {no|na $league}.",
    },
  ),
  "excerpt:menos_great_day_2": (
    portal: "portal:menos",
    part: Detail,
    when: [GreatDay],
    unless: [WonAlone],
    text: {
      "en": "Nobody was better than {$player}, who finished {$kda}.",
      "pt-BR": "Não teve ninguém melhor que {$player} na partida, com {$kda}.",
    },
  ),
},
```

- `part` is `Title`, `Summary`, `Result`, `Detail`, `WinnerSays`, `LoserSays` or `Next`, or one of those for [trash talk](#trash-talk). `WinnerSays` and `LoserSays` come before a [quote](#quotes), and `Next` closes the article with what comes next.
- `storyline` names the [storyline](storylines.md) it tells. Otherwise `when` lists the facts it needs, and without either it fits any match. A `Detail` always has one of them.
- `unless` lists the facts that it doesn't go with.
- `side` is `Won` or `Lost`, for a match in which a team of the portal's region played one from another region and won, or lost. Without it, the excerpt takes no side.
- `harsh: true` is for one that is hard on the loser.
- A title has at most 100 characters, a summary 160, and a paragraph 500. A name to fill in counts as it is written. Words with several forms count as the longest one.
- A name between `{$` and `}` is filled in by the game: `winner`, `loser`, `score` and `league`. It can also use the place, record and next opponent of each team. An excerpt about a streak can use `streak`, and one about a player or a game has the names and numbers of its fact, such as the player's nickname, role and kills. One about what a player [said before the match](storylines.md#facts-about-a-player) can also use `target`, `target_role` and `said`, a few of those words. The game adds the quotation marks. If a package has those words only in another language, the article shows them in that one.
- **Words between braces with `/` are alternatives, such as `{beat/get past/see off}`.** The game picks one for each article and keeps it, so one title can read in several ways. Each language can have its own number of them.
- A `Result` has to name `winner`, `loser` and `score`.
- A `WinnerSays` or `LoserSays` has to name `speaker`, and can use `speaker_role`. It has at most 160 characters. One that names `player` is only for a quote about someone else.
- Team names in a paragraph become links with the team's logo.
- After a name that ends with `!`, `?` or `.`, the game leaves out a full stop.
- A portal only has these excerpts if it writes `Results`.
- **A portal with excerpts has at least one title, one summary and one result that fit any match,** so it can always write about one. They have no `storyline`, `when`, `unless` or `harsh`, and name only `winner`, `loser`, `score` and `league`.
- **All excerpts of a portal have at least one language in common,** so an article never mixes two.

### Quotes

What people say about a match. Every portal can use them, after one of its own excerpts.

```ron
quotes: {
  "quote:mate_best_1": (
    by: Teammate,
    when: [Best],
    text: {
      "en": "Playing with {$player} makes my job so much easier.",
      "pt-BR": "Jogar com {$player} deixa tudo bem mais fácil.",
    },
  ),
  "quote:humble_1": (
    by: Winner,
    nature: Modest,
    text: {...},
  ),
},
```

- `by` is `Winner` or `Loser`, for anyone of that team, or `Player` or `Teammate`. `Player` is the one that the facts are about, so those two need a fact about a player, and the other two can't have one.
- `nature` is how the person has to be: `Ambitious`, `EasyGoing`, `Loyal`, `Restless`, `HotHeaded`, `Calm`, `HardWorking`, `LaidBack`, `Proud`, `Modest`, `TeamPlayer` or `Reserved`. Without it, anyone can say it.
- `when` and `unless` list facts, as in an excerpt.
- The text has no quotation marks, and at most 300 characters. It can name what its facts have except `said`, and `speaker`, for words that follow the gender of the one who talks.

### Trash talk

An article about a player who [provokes a rival](press.md#trash-talk), before a match or after a win, has parts and quotes of its own.

```ron
excerpts: {
  "excerpt:bode_taunt_title_1": (
    portal: "portal:bode",
    part: TauntTitle,
    when: [AboutPlayer],
    text: {
      "en": "{$speaker} calls out {$target} before they play: {$said}",
      "pt-BR": "{$speaker} manda recado para {$target}: {$said}",
    },
  ),
},
quotes: {
  "quote:taunt_team_1": (
    by: Talker,
    when: [AboutTeam],
    text: {
      "en": "{$target_team} are overrated. I really think we're the much better team.",
      "pt-BR": "A gente não tem medo {do|da $target_team}. A gente joga melhor e vai ganhar.",
    },
    short: {
      "en": "I really think we're the much better team",
      "pt-BR": "A gente joga melhor e vai ganhar",
    },
  ),
},
```

- **`part`** is one of these:

  | Part | What it is | At most |
  |---|---|---|
  | `TauntTitle` | The title | 100 characters |
  | `TauntSummary` | The summary | 160 |
  | `Opening` | Who plays whom, and when, or who just won. It has to name `speaker_team` and `target_team` | 500 |
  | `TalkerSays` | The words before the quote. They have to name `speaker` | 160 |
  | `Record` | What happened between the two teams before | 500 |
  | `TargetSays` | The words before the rival's answer. They have to name `speaker` | 160 |

- A quote is `by: Talker`, who provokes the rival, or `by: Target`, the rival who answers.
- They use only the [facts about trash talk](storylines.md#facts-about-trash-talk), and have no `storyline`. Other texts can't use those facts.
- **They can name** `speaker`, `speaker_role`, `speaker_team`, `target_team`, `league` and `weekday`, the day of the match. In `TargetSays` and a quote `by: Target`, the speaker is the rival, and the target is the one who provoked them.
- With `AboutPlayer`, and in an answer, a text can also name `target` and `target_role`. With `TalkerWonLast` or `TalkerLostLast` it can name `last_score`, and with one of the runs `streak`. With `JustWon`, `JustSwept` or `JustWonTitle` it can name `score`, where the winner comes first.
- **With one of those three in `when`, a text is for after a win. Every other one is for before a match.**
- **`short` is a few words of the quote for a title,** at most 60 characters, in every language of the quote. They have to be in it exactly like that, outside any braces. A quote `by: Talker` needs them, and no other has them. A `TauntTitle` names them with `said`, and the game adds the quotation marks.
- A portal with any of these parts writes `Interviews`. It has at least one `TauntTitle`, `TauntSummary`, `Opening` and `TalkerSays` that always fit, or one for `AboutPlayer` and one for `AboutTeam`. The same goes for after a win, beside `JustWon`, if the portal has any text for that. A portal without one never writes about it.

### Stories

A satirical article is one whole story.

```ron
stories: {
  "story:duck_signs": (
    portal: "portal:moita",
    text: {
      "en": (
        headline: "Duck signs for two seasons",
        summary: "Its salary is bread.",
        body: ["The duck arrived by bus.", ...],
      ),
      "pt-BR": (...),
    },
  ),
},
```

- A story names nothing from the game, so it has no words in braces except alternatives.
- A headline has at most 100 characters, a summary 160, and a body from one to five paragraphs of at most 500.
- **The game shows a story in the user's language, or else in English, or else in the first language of the file.**
- A portal only has stories if it writes `Satire`.

### Words that follow a name

In many languages, the words around a name change with its gender. Portuguese has "a FURADA" and "o Refluxo", and German also has "das".

```ron
teams: {
  "team:furada": (name: "FURADA", gender: {"pt-BR": Feminine}, ...),
},
```

- A team or a tournament has a gender for each language that needs one: `Masculine`, `Feminine` or `Neuter`. English needs none.
- **A text has every form of the word, and the game picks one.** The order is always masculine, feminine, and neuter if the language has it:

| In the text | For FURADA | For Refluxo |
|---|---|---|
| `{O\|A $winner} venceu` | A FURADA venceu | O Refluxo venceu |
| `a torcida {do\|da $loser}` | a torcida da FURADA | a torcida do Refluxo |
| `{$loser: cansado\|cansada}` | cansada | cansado |

- With the name last, the game writes the word and the name. With the name first and a colon, it writes only the word.
- This works for `winner`, `loser` and `league`.
- A name without a gender in that language gets the first form. So does a neuter name in a text with only two forms.
- The gender of the language that the text is in counts, even if the user chose another one.
- **English texts always write "a" before a number.** The game turns it into "an" where people say it, so `a {$streak}-match run` becomes "an 8-match run".

## Screens

None. The CLI has `esm validate <folder>...`, which takes the packages in order.

## Scenarios

### PKGE-001: A good world

- **Given** a package with start dates, a background, a region, a role, a team and a player
- **When** the user validates it
- **Then** the game shows its title, version and authors, and how many teams and players the world has

### PKGE-002: A value outside its limits

- **Given** a player whose laning is 120
- **When** the user validates the package
- **Then** the problem has the file, line and column, names `skills.laning`, and says that a skill goes from 1 to 99

### PKGE-003: A misspelled field

- **Given** a player with a field called `nicknam`
- **When** the user validates the package
- **Then** the problem names it and lists the fields a player has

### PKGE-004: Something that points at nothing

- **Given** a mod with a player in `team:nobody`, and no team with that id in any package
- **When** the user validates the world
- **Then** the problem is on that line of the mod's file

### PKGE-005: Every broken file is listed

- **Given** two files with a mistake each, one of them in the punctuation
- **When** the user validates the package
- **Then** both are listed, and nothing else

### PKGE-006: A later package replaces

- **Given** a base package with `team:jacare`, and a mod after it with its own `team:jacare`
- **When** the game loads both
- **Then** the world has one `team:jacare`, and it is the mod's

### PKGE-007: A misspelled list

- **Given** a file with a list called `player`
- **When** the user validates the package
- **Then** the problem is on that line, and lists the names it can have

### PKGE-008: A package without what it needs

- **Given** a mod that needs `base`
- **When** the user validates it alone, or puts it before `base`
- **Then** the problem names `base`

### PKGE-009: The same key twice

- **Given** a player whose languages list `pt` twice
- **When** the user validates the package
- **Then** the problem is on the line of the second one

### PKGE-010: A package made for a newer game

- **Given** a package in format 2, and a mod that needs it
- **When** the user validates both
- **Then** the only problem is that this game can't read format 2

### PKGE-011: Files are for people

- **Given** the same team, role and player in one file, and in three files in folders with other names
- **When** the game loads each package
- **Then** both give the same world

### PKGE-012: The same id twice in a package

- **Given** two files of a package that both have `player:pavio`
- **When** the user validates it
- **Then** the problem is on the second one, and names the file with the first

### PKGE-013: Several mistakes in one file

- **Given** a file with two players, each with a mistake
- **When** the user validates the package
- **Then** both are listed, each with its own line

### PKGE-014: A package that is too old

- **Given** a mod that needs `base` 1.2.0, and `base` 1.1.9
- **When** the user validates both
- **Then** the problem names `base` and both versions

### PKGE-015: A role without a name

- **Given** a mod that adds a role and doesn't name it
- **When** the user validates the world
- **Then** the problem is in the role's file, and says that `name` is missing

### PKGE-016: A role the game doesn't know

- **Given** a mod that adds a role called "Roamer", and a player with that role
- **When** the user opens that player's squad
- **Then** the player's role says "Roamer", in every language

### PKGE-017: A mod with another season

- **Given** a base package that starts in 2027, and a mod after it that starts in 2015
- **When** the game loads both
- **Then** a career starts in 2015

### PKGE-018: A world that can't start a career

- **Given** a package without start dates or backgrounds
- **When** the user validates it
- **Then** each one is a problem of its manifest

### PKGE-019: The roster date comes first

- **Given** a manifest whose roster date is the same as its season date, or later
- **When** the user validates the package
- **Then** the problem is on that line, and has the roster date

### PKGE-020: A team in a region that doesn't exist

- **Given** a team in `region:nowhere`, and no region with that id
- **When** the user validates the package
- **Then** the problem is on that line

### PKGE-021: A region or background the game doesn't know

- **Given** a mod that adds a region called "Oceania" and a background called "Chess coach"
- **When** the user starts a new game
- **Then** both show the text of the package, in every language

### PKGE-022: A team with a logo

- **Given** a base package whose team has a logo, and a mod that replaces the team and gives it none
- **When** the game loads the base alone, and then both
- **Then** the team has its logo, and then none

### PKGE-023: A logo that isn't there

- **Given** a team whose logo names a file that its package doesn't have
- **When** the user validates the package
- **Then** the problem is on that team, and names the file

### PKGE-024: A logo that isn't a picture

- **Given** a team whose logo is a text file called `logo.svg`
- **When** the user validates the package
- **Then** the only problem is that file

### PKGE-025: A picture that is too large

- **Given** a player whose picture is a PNG of 2000 × 2000 pixels
- **When** the user validates the package
- **Then** the problem is that file, and says its size and the largest one allowed

### PKGE-026: A player without pronouns

- **Given** a player whose file doesn't say how people refer to them
- **When** the game loads the package
- **Then** the player has They, and there is no warning

### PKGE-027: A player with a picture

- **Given** a base package whose player has a picture, and a mod that replaces the player and gives them none
- **When** the game loads the base package, and then both
- **Then** the player has their picture, and then none

### PKGE-028: A colour that isn't one

- **Given** a team whose main colour is `"red"`
- **When** the user validates the package
- **Then** the problem names `color`, and shows how to write one, such as `"#e5203a"`

### PKGE-029: A scene from a mod

- **Given** a mod with a scene for transfers
- **When** a transfer happens in a career with that mod
- **Then** its article can show that scene, in the teams' colours

### PKGE-030: An excerpt with an unknown name

- **Given** an excerpt with `{$winer}`
- **When** the game reads the package
- **Then** the problem has the file, the line and the names that the excerpt can use

### PKGE-031: An excerpt for another kind of portal

- **Given** an excerpt of a portal that only writes satire
- **When** the game reads the package
- **Then** the problem names the portal and the kinds it writes

### PKGE-032: A team has a gender in a language

- **Given** a team with `gender: {"pt-BR": Feminine}`
- **When** the game reads the package
- **Then** Portuguese texts use the feminine forms for it, and English ones don't change

### PKGE-033: A word that follows something without a gender

- **Given** a text with `{o|a $score}`
- **When** the game reads the package
- **Then** the problem has the file, the line and the gaps that the text can use

### PKGE-035: A result without the score

- **Given** a `Result` excerpt that doesn't use `{$score}`
- **When** the game reads the package
- **Then** the problem says which names are missing, and in which language

### PKGE-036: A portal that can't write about every match

- **Given** a portal whose only title is about an upset
- **When** the game reads the world
- **Then** the problem names the portal and the part that is missing

### PKGE-037: A portal without a common language

- **Given** a portal with an excerpt only in Korean, and others only in English
- **When** the game reads the world
- **Then** the problem names the portal

### PKGE-038: A fact that doesn't exist

- **Given** a scene with `when: [Upsett]`
- **When** the game reads the package
- **Then** the problem has the file, the line and every fact that there is

### PKGE-039: A quote by nobody in particular

- **Given** a quote by a `Teammate` without a fact about a player
- **When** the game reads the package
- **Then** the problem says that it needs one

### PKGE-040: A result in trash talk

- **Given** a `TauntTitle` with `when: [Upset]`, or a `Title` with `when: [AboutTeam]`
- **When** the game reads the package
- **Then** the problem names the fact that doesn't go there

### PKGE-041: A few words that nobody said

- **Given** a quote by a `Talker` whose `short` isn't in its `text`
- **When** the game reads the package
- **Then** the problem has the file, the line and the quote

### PKGE-042: A portal that can't write about every provocation

- **Given** a portal whose only `TauntTitle` is for `AboutPlayer`
- **When** the game reads the world
- **Then** the problem names the portal and the part

### PKGE-043: Only an opening for after a win

- **Given** a portal whose only text with `JustWon` is an `Opening`
- **When** the game reads the world
- **Then** the problem names each part that is missing for after a win

### PKGE-044: A champion that differs from its class

- **Given** a tank with `strengths: (mobility: 4)`, and a class with a mobility of 2
- **When** the game reads the package
- **Then** the champion's mobility is 4, and its other strengths are those of the class

### PKGE-045: A strength outside its limits

- **Given** a class with a toughness of 6, or a strategy with fights at 3
- **When** the game reads the package
- **Then** the problem has the file, the line and the limits

### PKGE-046: A patch for an objective that isn't there

- **Given** a patch that changes or removes an objective that the map doesn't have on that day, or adds one that it has
- **When** the game reads the world
- **Then** the problem names the patch and the objective

### PKGE-047: A player who knows a champion

- **Given** a player whose file says `"champion:pedregulho": Signature` and nothing about other champions
- **When** a career starts
- **Then** the player is at Signature with that champion and at Novice with every other

## Open questions

None.
