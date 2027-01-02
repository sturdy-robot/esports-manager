<!--
SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>

SPDX-License-Identifier: GPL-3.0-or-later
-->

# Design language

- **Status:** Accepted on 2026-12-30.
- **Mockups:** the pictures here are the approved ones.
- **Components:** [components.md](components.md).

## Principles

1. **Dense but calm.** Tables and facts stay on screen. Greys carry them, and corners are square.
2. **Cyan means you can act.** It marks buttons, links, the current item and the user's turn in the draft, and nothing else.
3. **Icons first, words close by.** Every button, activity, role and team has an icon. Labels are short, one or two words when that is clear.
4. **Colour never works alone.** Position, shape, an icon or a word says the same thing.
5. **Dark and light are equals.** Every component is designed and tested in both.

## Colour

| Token | Dark | Light | Use |
|---|---|---|---|
| `--surface-base` | `#131518` | `#eceef1` | Behind everything, inside fields |
| `--surface-sunken` | `#0e1012` | `#e3e6ea` | Sidebar, bottom bar |
| `--surface-raised` | `#1b1e22` | `#f9fafb` | Cards, lists, dialogs |
| `--surface-active` | `#25292e` | `#e9ecf0` | Hovered or selected |
| `--surface-action-soft` | `#1c333f` | `#d6edf8` | A card's main button, bulk actions |
| `--text-primary` | `#e6e8eb` | `#1c2025` | Main text |
| `--text-muted` | `#a4abb4` | `#535b65` | Labels and details |
| `--text-link` | `#6fd0f9` | `#0a6690` | Links, the line on a selected item |
| `--text-warning` | `#e8b66b` | `#8a5300` | Needs attention |
| `--text-danger` | `#f2968d` | `#a4332a` | Broken or destructive |
| `--border-control` | `#7b838d` | `#7a838e` | Edges of buttons and fields |
| `--divider` | `#2e3338` | `#d5dae0` | Between rows, decoration only |
| `--focus-ring` | `#80e5ff` | `#0a6690` | Keyboard focus |
| `--action` | `#4fc3f7` | `#4fc3f7` | The main button, from the logo |
| `--action-hover` | `#80e5ff` | `#80e5ff` | |
| `--action-pressed` | `#2ea9e0` | `#2ea9e0` | |
| `--on-action` | `#06181f` | `#06181f` | Text on the main button |
| `--danger` | `#f2968d` | `#a4332a` | Confirming something destructive |
| `--on-danger` | `#2b0a07` | `#ffffff` | Text on it |
| `--meter-fill` | `#b9c0c8` | `#5d6671` | Bars |
| `--meter-track` | `#33383e` | `#d5dae0` | |

- The logo's cyan is too pale for text on light grey, so light links use a deeper shade.
- Each `--text-*` colour has a contrast of at least 4.5 on each `--surface-*`. Borders of controls and the focus ring have at least 3.
- **Only morale, results and OVR use a coloured scale.** For morale, from very high to very low, its tiles are `#4fc37a`, `#b4cf4a`, `#f2cf4a`, `#f0964a` and `#ee6a62`, with an arrow in `#14161a`, in both themes. The arrow turns from up to down, so the scale also reads without colour.
- **Results** are a green `#4fc37a` tile for a win, a grey `#b9c0c8` one for a draw and a red `#ee6a62` one for a loss. Each always has its letter, in the user's language.
- **OVR** has five steps: 90 and up, the 80s, the 70s, the 60s, and below 60. The user chooses between coloured numbers, which is the default, and coloured tiles. The number is always there, so the colour is only a help. Tiles use the five morale colours with `#14161a` text. Numbers use these:

  | Step | Dark | Light |
  |---|---|---|
  | 90 and up | `#4fc37a` | `#17693a` |
  | 80s | `#b4cf4a` | `#4f600a` |
  | 70s | `#f2cf4a` | `#735600` |
  | 60s | `#f0964a` | `#8f4500` |
  | Below 60 | `#f2968d` | `#a4332a` |
- Team crests keep their own colours.
- **A team's main colour appears only in the scene of a news article.** Scenes are dark in both themes, so white scores and logos read well on them.

## Type

One family, **Geist**, in weights 400, 500 and 600. The game works offline, so the font ships with it, under the OFL-1.1 licence. It covers Latin, Vietnamese and Cyrillic. Other scripts use the system font.

| Size / line | Use |
|---|---|
| 44 / 48, 600 | The score of a match, on its own page |
| 26 / 32, 600 | Page title |
| 22 / 28, 600 | A person's or team's name, a big number |
| 18 / 24, 600 | Section, dialog title |
| 16 / 24, 600 | Card title |
| 14 / 20, 400 | Body. 600 for names and exact ratings |
| 13 / 20, 400 | Labels and table headers |

Sizes are at 100% text and are written in rem. Digits have equal widths, so numbers line up.

## Space and size

- Gaps are 4, 8, 12, 16, 20, 24, 32 or 40.
- Anything pressable is at least 44 by 44, on every device ([ADR 0010](../adr/0010-desktop-and-mobile.md)). A table row that opens something is therefore 44 high.
- Corners are square. Radio buttons are round, because that shape says "only one".
- Cards have no border or shadow. Menus, lists and dialogs that float have a `--border-control` edge.

## States

| State | How it looks |
|---|---|
| Hovered | `--surface-active` |
| Pressed | One step stronger |
| Focused | A 2-pixel ring around the whole control, 2 pixels away |
| Selected | A 3-pixel line and heavier text. The line is on the left in lists, at the bottom in rows of choices |
| Unavailable | Dashed edge, muted text, still focusable, and the reason beside it |
| Busy | A spinner and a present-tense label. It can't be pressed twice |
| Invalid | A 2-pixel red edge, an icon, and how to fix it |

## Icons

- Line icons on a 24 by 24 grid, 1.7 thick.
- One icon has one meaning in the whole game.
- What an icon stands for is explained once, on the [Help page](../specs/help.md). Screens don't repeat it. Mastery shows its icon and name, for example, and never "+30%".
- Every icon has a name. It shows on hover, focus and a long press, and screen readers say it.
- In tables, lists and cards, the user chooses in the [settings](../specs/settings.md) which groups of icons have a word beside them.
- Packages supply team crests, as SVG files. A team without one gets an empty square.
- Packages can supply player pictures. A player without one gets a silhouette.
- Packages supply news portals' logos and the scenes behind articles, as SVG files. A scene is decoration, so screen readers skip it.
- Packages can supply champion pictures. A champion without one gets a figure for its class, with a symbol behind it.

| Group | Icons |
|---|---|
| Activities | Scrim, strategy, review, practice, solo queue, stream, rest, match |
| MOBA roles | Top, jungle, mid, bot, support |
| Champion classes | Mage, tank, marksman, enchanter, fighter, assassin |
| Mastery | Novice, practiced, proficient, expert, master, signature |
| Places | Home, inbox, news, squad, practice plan, staff, talent, transfers, tournaments, finances, meta, champions, help, settings |
| Game | Resume, load, save, automatic save, world, import, export, delete, no team, leave, report a bug |
| Answers | Listen, encourage, be direct, demand more |
| Actions | Continue, talk, contract, edit, skip, release, compare, filter, add, done, close, retry, more |
| Match | Play, pause, to the end, fight, tower, dragon, Baron, gold, ban, swap |
| Performance | Terrible, bad, good, awesome, excellent, perfect |
| Views | List, cards, tiers |
| Signals | Warning, good to know, locked, last day to answer |

## Layout

- **Wide:** a sidebar that collapses to icons, a top bar with the team, search, theme and **Continue**, then the page. **Help** and **Settings** are at the bottom of the sidebar. When the window is short, the places above them scroll and they stay.
- **Compact:** a bottom bar with five places, and **Continue** above it. The fifth place, "More", lists everything else, Meta, Help and Settings included.
- **Outside a career**, on the main menu and in new game and load game, there is no sidebar. The main menu is only the full logo and buttons in the centre, with the links at the bottom left and the version at the bottom right. A task with steps has Back and Next at the bottom, in the same place on every step.
- **In a match** there is no sidebar or bottom bar. The top has both teams with the score or the turn between them, and the main button is at the bottom. An arrow at the top left goes back to Home until the first game starts.
- A component measures its own container, in rem. Larger text therefore switches to the smaller layout sooner, and nothing gets cut.
- With very large text, the bottom bar shows the word only for the current place.

## People and teams

- **Mentions:** wherever the game names a player it shows their picture, and wherever it names a team it shows the crest. Both open their page, in tables and in sentences too. Inside a row or card that is already one link, only the picture shows.
- **Pages:** a player opens on their own page, never in a panel beside a list. On wide screens its content is in tabs, below a card with the picture, role and ratings and a card with the contract and personal facts.
- **Views:** a list of people can switch between a list and cards. Both show the same people and lead to the same pages. The game remembers the choice for each screen.

## Words

- Buttons are verbs: "Prepare", "Release Pavio". The button that ends the turn is always "Continue", and no other button uses that word. On a match day it becomes "Play match". Opening the last save is "Resume", and moving through steps is "Next".
- Labels must still fit when Portuguese makes them longer. They wrap and never shrink.

## Pictures

### Foundations

![Colours, type, spacing and icons, dark](mockups/foundations-dark.webp)
![Colours, type, spacing and icons, light](mockups/foundations-light.webp)

### Home

![The Home screen, dark](mockups/home-dark.webp)
![The Home screen, light](mockups/home-light.webp)
![The Home screen on a phone, dark](mockups/home-compact-dark.webp)
![The Home screen on a phone, light](mockups/home-compact-light.webp)

### Inbox

![The inbox with a message open, dark](mockups/inbox-dark.webp)
![The inbox with a message open, light](mockups/inbox-light.webp)
![After an answer](mockups/inbox-answered-now-dark.webp)
![A scrim request](mockups/inbox-scrim-dark.webp)
![A sponsor's offer](mockups/inbox-offer-dark.webp)
![Choosing Continue with messages on their last day](mockups/inbox-continue-dark.webp)
![Promises](mockups/inbox-promises-dark.webp)
![Answered messages](mockups/inbox-history-dark.webp)
![No messages](mockups/inbox-empty-dark.webp)
![The inbox while it loads](mockups/inbox-loading-dark.webp)
![The inbox can't open](mockups/inbox-error-dark.webp)
![The inbox on a phone](mockups/inbox-compact-dark.webp)
![A message on a phone](mockups/inbox-message-compact-dark.webp)
![Choosing Continue on a phone](mockups/inbox-continue-compact-dark.webp)

### News

![Articles, dark](mockups/news-articles-dark.webp)
![Articles, light](mockups/news-articles-light.webp)
![One article](mockups/news-story-dark.webp)
![The feed, choosing an answer, dark](mockups/news-feed-dark.webp)
![The feed, choosing an answer, light](mockups/news-feed-light.webp)
![The feed with no answers left](mockups/news-used-dark.webp)
![The forum, dark](mockups/news-forum-dark.webp)
![The forum, light](mockups/news-forum-light.webp)
![The portals, and the scenes for each kind of news](mockups/news-pictures-dark.webp)
![No news yet](mockups/news-empty-dark.webp)
![Articles while they load](mockups/news-loading-dark.webp)
![The feed can't open](mockups/news-error-dark.webp)
![Articles on a phone](mockups/news-articles-compact-dark.webp)
![One article on a phone](mockups/news-story-compact-dark.webp)
![The feed on a phone](mockups/news-feed-compact-dark.webp)
![Choosing an answer on a phone](mockups/news-answer-compact-dark.webp)
![The forum on a phone](mockups/news-forum-compact-dark.webp)
![A thread on a phone](mockups/news-thread-compact-dark.webp)

### Press and trash talk

![The result, with the press conference](mockups/press-invite-dark.webp)
![A question, dark](mockups/press-question-dark.webp)
![A question, light](mockups/press-question-light.webp)
![A question on a phone](mockups/press-question-compact-dark.webp)
![After the press conference](mockups/press-done-dark.webp)
![A player provokes one of the user's](mockups/news-trash-talk-dark.webp)
![An article with quotes](mockups/news-quotes-dark.webp)
![An article with quotes on a phone, with the assistant's answer](mockups/news-quotes-compact-dark.webp)
![Trash talk before a fourth final](mockups/news-one-sided-dark.webp)
![A perfect game in a final](mockups/news-perfect-game-dark.webp)

### People

![A streamer's page, dark](mockups/person-streamer-dark.webp)
![A streamer's page, light](mockups/person-streamer-light.webp)
![A caster's page](mockups/person-caster-dark.webp)
![The page of another team's coach](mockups/person-coach-dark.webp)
![A streamer's social page, dark](mockups/social-streamer-dark.webp)
![A streamer's social page, light](mockups/social-streamer-light.webp)
![A fan's social page](mockups/social-fan-dark.webp)
![A team's social page](mockups/social-team-dark.webp)
![A streamer on a phone](mockups/person-streamer-compact-dark.webp)
![A retired legend on a phone](mockups/person-legend-compact-dark.webp)
![A streamer's social page on a phone](mockups/social-streamer-compact-dark.webp)

### Match day

The first version has these pages. They show only what the game can already do, and grow into the ones below:

![The first version: Home, before the match, and the result](mockups/first-match-dark.webp)
![The first version on a phone](mockups/first-match-compact-dark.webp)

The full design:

![Home on a match day](mockups/home-match-day-dark.webp)
![Before the match](mockups/match-day-dark.webp)
![The draft, the user's pick, dark](mockups/draft-pick-dark.webp)
![The draft, the user's pick, light](mockups/draft-pick-light.webp)
![The draft, the other team's pick](mockups/draft-other-team-dark.webp)
![The draft, the user's ban](mockups/draft-ban-dark.webp)
![Who plays what](mockups/draft-roles-dark.webp)
![A game with commentary, dark](mockups/match-live-dark.webp)
![A game with commentary, light](mockups/match-live-light.webp)
![Between games](mockups/match-break-dark.webp)
![The result](mockups/match-result-dark.webp)
![The draft on a phone, the user's pick](mockups/draft-pick-compact-dark.webp)
![The draft on a phone, the other team's pick](mockups/draft-other-team-compact-dark.webp)
![A game on a phone](mockups/match-live-compact-dark.webp)
![Between games on a phone](mockups/match-break-compact-dark.webp)
![The result on a phone](mockups/match-result-compact-dark.webp)

### Main menu

![The main menu, dark](mockups/start-dark.webp)
![The main menu, light](mockups/start-light.webp)
![The main menu before the first career](mockups/start-first-dark.webp)
![The main menu on a phone](mockups/start-compact-dark.webp)

### Bug report

![Describing the bug](mockups/report-describe-dark.webp)
![Checking the report](mockups/report-check-dark.webp)
![Sending the report](mockups/report-send-dark.webp)
![Checking the report on a phone](mockups/report-compact-dark.webp)

### New game

![Choosing a world](mockups/new-world-dark.webp)
![Choosing a part of the user's own picture, dark](mockups/new-picture-dark.webp)
![Choosing a part of a small picture, light](mockups/new-picture-small-light.webp)
![Creating the coach, here with the user's own picture](mockups/new-picture-done-dark.webp)
![A file that can't be used](mockups/new-picture-error-dark.webp)
![Choosing a part on a phone](mockups/new-picture-compact-dark.webp)
![Choosing a team](mockups/new-team-dark.webp)
![Choosing when to start](mockups/new-start-dark.webp)
![Choosing a team on a phone](mockups/new-team-compact-dark.webp)

### Load game

![Load game](mockups/load-dark.webp)
![A damaged save](mockups/load-damaged-light.webp)
![Naming a save](mockups/load-rename-dark.webp)
![Deleting a career](mockups/load-delete-dark.webp)
![Load game on a phone](mockups/load-compact-dark.webp)
![Deleting a save on a phone](mockups/load-delete-compact-dark.webp)

### Settings

![General settings](mockups/settings-general-dark.webp)
![The champion list without words, pointing at a role](mockups/champions-icons-dark.webp)
![Accessibility settings](mockups/settings-accessibility-dark.webp)
![Files](mockups/settings-files-dark.webp)
![Settings on a phone](mockups/settings-compact-dark.webp)
![The More page on a phone](mockups/more-compact-dark.webp)

### Meta

![Meta, overview, dark](mockups/meta-dark.webp)
![Meta, overview, light](mockups/meta-light.webp)
![Meta, patch notes](mockups/meta-notes-dark.webp)
![Meta on a phone](mockups/meta-compact-dark.webp)

### Champions

![The champion list, dark](mockups/champions-dark.webp)
![The champion list, light](mockups/champions-light.webp)
![Champions by tier, dark](mockups/champions-tiers-dark.webp)
![Champions by tier, light](mockups/champions-tiers-light.webp)
![Champions by tier on a phone](mockups/champions-tiers-compact-dark.webp)

### One champion

![A champion, overview, dark](mockups/champion-dark.webp)
![A champion, overview, light](mockups/champion-light.webp)
![Who plays a champion](mockups/champion-players-dark.webp)
![A champion's history](mockups/champion-history-dark.webp)
![A champion on a phone](mockups/champion-compact-dark.webp)

### Help

![Help, basics, dark](mockups/help-dark.webp)
![Help, basics, light](mockups/help-light.webp)
![Help, players](mockups/help-players-dark.webp)
![Help, matches](mockups/help-matches-dark.webp)
![Help, club](mockups/help-club-dark.webp)
![Help, icons, dark](mockups/help-icons-dark.webp)
![Help, icons, light](mockups/help-icons-light.webp)
![Help on a phone](mockups/help-compact-dark.webp)

### Squad

![Squad as a list, dark](mockups/squad-dark.webp)
![Squad as a list, light](mockups/squad-light.webp)
![Squad as cards, dark](mockups/squad-cards-dark.webp)
![Squad as cards, light](mockups/squad-cards-light.webp)
![Squad as a list on a phone](mockups/squad-compact-dark.webp)
![Squad as cards on a phone](mockups/squad-cards-compact-dark.webp)

### Player

![A player's overview, dark](mockups/player-overview-dark.webp)
![A player's overview, light](mockups/player-overview-light.webp)
![A player's skills](mockups/player-skills-dark.webp)
![A player's champions](mockups/player-champions-dark.webp)
![A player's matches](mockups/player-matches-dark.webp)
![A player's contract](mockups/player-contract-dark.webp)
![A player's talks](mockups/player-talks-dark.webp)
![A player's posts](mockups/player-posts-dark.webp)
![A player on a phone](mockups/player-compact-dark.webp)
