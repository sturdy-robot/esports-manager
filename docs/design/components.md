<!--
SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>

SPDX-License-Identifier: GPL-3.0-or-later
-->

# Components

- **Status:** Accepted on 2026-12-30, with the [design language](README.md).

Screens are built from these. When a screen needs something new, add it here first. The names are the names in code, under `src/components/ui`. Those marked "ours" have no Radix base and need their own keyboard and screen-reader tests ([ADR 0007](../adr/0007-accessibility.md)).

## Actions and choices

| Component | Use it for | Rules | Built on |
|---|---|---|---|
| `Button` | Any action | Kinds: main, card, normal, quiet, danger and destroy. Danger leads to a `Question`, and destroy is the answer that can't be undone. Icon and a short verb. "Continue" has its arrow after the word. One main button per screen, one card button per card. In the main menu each fills its row | Native button |
| `IconButton` | A well-known action with no room for a word | Always named. When it is unavailable, its name also says why | Native button, Radix Tooltip |
| `DelegateButton` | Leaving a task to the assistant | Sits beside the task's own button and has the assistant's name | `Button` |
| `SegmentedChoice` | Two to four short options that apply at once | More options become a `Select` | Radix Radio Group |
| `ChoiceCards` | One of a few big choices that need explaining, such as a team or a save | Picture, title, a line or two and at most one number or detail at the other end. The selected card has a tick and a line. A card that can't be picked says why | Radix Radio Group |
| `PicturePicker` | One of a set of pictures | Each picture has words for screen readers. The selected one has a frame and a line. A button that adds a picture goes above the others | Radix Radio Group |
| `PhotoSquare` | The square part of a photo to keep | Dragging, pulling a corner, pressing where the middle should be, or arrow keys. Buttons beside it do the same. Its lines have the same colours over every photo | Ours |
| `PartPicture` | That part as the game will show it | At a large size and at the size of a list | Ours |
| `AnswerGroup` | Answers with no right order, as in a talk | Two per row, or all four in one row when they fit | `Button` |

## Fields

| Component | Use it for | Rules | Built on |
|---|---|---|---|
| `Field` | The label, help and error around every control below | The label is above and always visible. An error replaces the help and says how to fix it | Ours |
| `TextField` | Short or long text | | Native input |
| `NumberField` | Money, lengths, skills | Buttons and typing. Shows its limit in the help | Ours |
| `Select` | Up to about ten fixed options | The current one has a tick | Radix Select |
| `Combobox` | Long lists: champions, teams, players | Filters while typing, underlines the match and announces the count. A picture, such as a flag, goes before the name. Extra facts on the right. An option that can't be picked says why | Ours |
| `MultiCombobox` | Several from a long list | Chosen items are chips with a remove button | Ours |
| `Checkbox` | Choices that wait for Save | Has a "some" state | Radix Checkbox |
| `RadioGroup` | One of a few, in a form | | Radix Radio Group |
| `Switch` | A setting that applies at once | Says On or Off | Radix Switch |
| `Slider` | An amount that the user finds by looking at what it does | A button at each end changes it in steps. For an exact number, use `NumberField` | Radix Slider |
| `Setting` | One row in the settings | A name, a line of help and one control that applies at once | Any control above |
| `Calendar` | Picking a day | A dot is a match day. Today is underlined | Ours |

## Cards and data

| Component | Use it for | Rules | Built on |
|---|---|---|---|
| `Card` | Every group of content | A title, at most one link or tag on the right, content, then buttons. Never inside another card | Ours |
| `LeagueTable` | The user's league on another page | The same table as on the league's page, with a link to it | `Card` |
| `LinkList` | Things to open, such as the inbox | The whole row is one link | Native list |
| `DetailList` | Names and values, such as a contract | | Native `dl` |
| `Facts` | Two to four numbers at the top of a page | A change is written in words | Native `dl` |
| `Tag` | A fact about something | Never pressable. Amber and red have an icon | Ours |
| `Count` | How many things wait | Announced with what it counts | Ours |
| `Crest` | A team or a tournament | Beside its name | Ours |
| `PlayerPicture` | A player | Beside the player's name. An empty square until the picture is there, and a silhouette when the package has none | Ours |
| `Flag` | A country | Beside the country's name. A thin line keeps white flags visible | `flag-icons` |
| `CoachPicture` | The user's coach | Beside words. It comes with the game, not with a package | Ours |
| `TeamLink`, `PlayerLink` | Every mention of a team or a player | Crest or picture, then the name, as one link. A smaller version fits in a sentence | Native link |
| `PlayerCard` | A player in the cards view | Picture, OVR, potential, name, role, stamina, morale, form, last match and best champion. The name opens the page | `Card`, `PlayerLink` |
| `PlayerDeck` | The cards of the cards view | As many side by side as fit | Native list |
| `PlayerName` | A table's first cell in New Game, where a player has no page yet | Picture, then the name | `PlayerPicture` |
| `DetailList` | A few names with one value each | The value is at the end of the line and goes under the name when both don't fit | Native description list |
| `PlayerRow` | A player where a table has no room for columns | Picture, name, role, morale if the player is the user's, and OVR. Wraps with large text | `PlayerPicture`, `RoleIcon`, `Morale` |
| `ViewSwitch` | Showing people as a list or as cards | Beside the page title. Icon and word | Radix Radio Group |
| `RoleIcon`, `ClassIcon`, `ActivityIcon` | A role, a champion class or an activity | With its word where there is room | Ours |
| `Ovr` | A player's OVR | Five colours, as numbers or as tiles. The user chooses in the settings | Ours |
| `Rating` | Skills, potential | Bold means exact. A range stays a range. Potential says "likely" | Ours |
| `Morale` | A player's morale | Five arrows: up is very high, then high, okay, low, and down is very low | Ours |
| `Form` | A player's form | Five icons: hot, good, steady, poor, cold. A filled tile marks the two extremes | Ours |
| `Performance` | How a player did in one match | Six icons: a skull for terrible, a crossed star for bad, then a star that fills up for good, awesome and excellent, and a crown for perfect | Ours |
| `Mastery` | How well a player knows a champion | Six hexagon badges that fill up: a dot for novice, one to three chevrons, a solid core for master, and a filled badge with a signature. A range shows both ends | Ours |
| `Result`, `LastFive` | Won, drawn or lost, once or for the last five matches | A coloured tile with a letter. The newest is at the end | Ours |
| `Meter` | Stamina, skills, synergy | Never without its number or word | Ours |
| `LeadArticle` | The newest article, at the top of the news | Picture, headline, summary, a button that opens it, then its `Byline`. Side by side where there is room | `ArticlePicture` |
| `SmallArticle` | The articles after it | Picture, headline as the link, summary, `Byline` | `ArticlePicture` |
| `ArticlePicture` | The scene of an article | With both logos and the score if it is about a match, in the order of the match. Dark in both themes. Logos shrink when large text leaves no room. Screen readers skip it, because the headline says the same | Ours |
| `Byline` | Where an article comes from | The portal's logo and name, then the day | Ours |
| `EntityRow` | A person, team or champion in a list | Icon, name, one line of detail, rating | Ours |
| `ChampionPicture` | A champion, square or tall | The package's picture, or a figure for its class. The champion's name is always with it, or in its tooltip | Ours |
| `ChampionLink` | Every mention of a champion | `ChampionPicture`, then the name | Native link |
| `HelpTopic` | One mechanic on the Help page | A title, two or three sentences, and a link with the icon of its screen | `Card` |
| `HelpLink` | Beside the title of a card with an icon scale | A question mark that opens Help at that scale | Native link |
| `ChampionTier` | How strong a champion is on this patch | A letter in a square, S filled. No colour scale | Ours |
| `PatchChange` | How a patch changed a number | An arrow and a word, never a colour | Ours |
| `TalkCard` | A 1on1 | Their words, what you know, your answers, and afterwards the reaction in words | `Card`, `AnswerGroup` |

In tables, lists and cards, `Morale`, `Form` and `Performance` show the icon alone, and roles, classes, mastery and activities add the word. The user can change that for each group. A profile always has the word. One shared component draws the icon, the word and the tooltip, so every group works the same way.

## Tables

`DataTable` is ours and uses native table elements.

- Names are on the left. Numbers line up on the right.
- A sortable header is a button, and the sorted column is announced.
- The first cell opens the row. Other actions are in a menu at the end of it.
- Filters sit above, with the number of results. Selecting rows shows the bulk actions.
- Each column has a priority. When the container gets narrow, the least important columns leave first. The detail page still has them.
- In the narrowest containers the table becomes a `LinkList`, with filters and sorting in a `Sheet`. It never scrolls sideways.
- Only the visible rows are drawn when there are many.

## Navigation and layers

| Component | Use it for | Rules | Built on |
|---|---|---|---|
| `Shell` | The bars around every page of a career | Picks the layout from its own width in rem. Only the page scrolls, so a bar never covers what has the focus. In a very low window, or a small one with very large text, everything scrolls | `Sidebar`, `BottomBar`, `TopBar` |
| `Sidebar` | Every place, in a wide window | Collapses to icons, by choice or when there is no room for words. Each icon shows its name beside it. The last places stay in view | Native nav |
| `BottomBar` | Up to five places, in a small window | The main button is above it. The last place, "More", leads to the rest and is marked on their pages too. With very large text only the current place has its word | Native nav |
| `TopBar` | The user's team, and what works on every page | Under the team: the day, and its place in the league once it has played. Home has the day as its title, so the bar leaves it out there | Native header |
| `PlaceLink` | One place in either bar | A line marks the current one. A number says how many things there need the user | Native link |
| `Tabs` | Parts of one thing | Wrap when labels are long. A tab can show how many things there need the user | Radix Tabs |
| `Steps` | A task with a fixed order | Finished steps have a tick and go back. Later ones wait. In compact only the current one shows its name | Native ordered list |
| `BackLink` | Leaving a detail page | Says where it goes | Native link |
| `Menu` | Actions that don't fit | Never the only way to something important | Radix Dropdown Menu |
| `Dialog` | A decision that must be finished | Escape closes it, and a press outside doesn't. It fills a small window, with a cross in place of Cancel | Radix Dialog |
| `Note` | How something that the user asked for went, such as an export | A tick, or a red warning, and a sentence. It stays at the top of the page until the next one | Live region |
| `Question` | A short question over the page, such as a new name, or whether to delete something | For something that can't be undone, it names what is lost and the safe button has the focus. In a small window it is at the bottom, near the thumb | Radix Dialog |
| `Sheet` | Filters and menus in compact | Rises from the bottom | Radix Dialog |
| `Explanation` | A game term | A dotted line under the word. Works by click, touch and keyboard | Radix Popover |

## Matches

The genre's names and rules come from its crate, so these only show what they are given.

| Component | Use it for | Rules | Built on |
|---|---|---|---|
| `MatchHeader` | The top of every match screen | Both crests and names, with the score, time or step between them | Native header |
| `MatchFrame` | Every page of a match | No sidebar or bottom bar, because only the match counts now. The way back to Home is there only until the match starts. In a small window the crests are enough, and the heading has the names for screen readers | `MatchHeader` |
| `Bracket` | A play-in or playoffs | Lines only where there is room for them, which the game's first window has. Otherwise a list, one part at a time. A play-in has its matches beside each other. An empty place says what decides it, and matches with the same name have a letter. Screen readers get the list | `SegmentedChoice` |
| `LineUp` | The five who play | Picture, name, role and OVR. The other team's OVR is a range. A row is a line on a phone | `Card` |
| `TeamForm` | How a team is doing | Its place, then `LastFive`. Before the first match it shows nothing | `LastFive` |
| `TurnBar` | Whose turn it is in the draft | Words, an arrow towards the team, and a filled half. Cyan only for the user. A new turn is announced | Ours |
| `TurnTimer` | The time left | Digits and a shrinking line. Announced at 10 and 5 seconds, not every second. Hidden when the limit is off | Ours |
| `PickCard` | One pick in the draft | States: waiting, next, choosing, locked. While choosing, it says that nothing is locked in | Ours |
| `BanList` | One team's bans | A line crosses the picture. Each has its name for screen readers | Native list |
| `DraftDock` | Picks and bans at the bottom | One team on each side, the button that locks in between them. Stays in view while the page scrolls | `PickCard`, `BanList` |
| `ChampionPicker` | Choosing a champion | Search and roles above. Each shows its tier and the best mastery in the team. Banned and picked ones stay in place and say so | Ours |
| `SuggestionList` | The assistant's three suggestions | Picture, name, role and one reason | Radix Radio Group |
| `TeamComparison` | What each team is good at | Five steps on each side of a word, and a line for early, mid and late | Ours |
| `Commentary` | A game in words | Newest first, with the time, what happened and why. Announced as the settings say | Native ordered list |
| `GoldLead` | Who is ahead | One neutral line around zero, with both teams named | Ours |
| `TeamTalk` | A talk with the whole team | Someone's words, what the talk can do, and the answers. Once used, it shows the reaction in words | `Card`, `AnswerGroup` |
| `PressInvite` | The press conference on the result page | How many questions, the portals and what they want to hear about. Two equal buttons | `Card` |
| `PressQuestion` | One question | The portal, the question as the heading, and the answers | `AnswerGroup` |
| `QuestionList` | All the questions | The user's answers so far and what they changed. A line marks the current one | Native ordered list |
| `Effect` | Who an answer affects | A picture, logo or icon, an arrow with the colours of `Morale`, and a word. Without an arrow, the words say it | Ours |
| `Quote` | What someone said | A line at the side and quotation marks. The name is before or after it, never inside | Native `blockquote` |

The pulse around the user's pick stops when the user prefers less motion.

## Inbox

| Component | Use it for | Rules | Built on |
|---|---|---|---|
| `MessageList` | What waits for an answer | Grouped by the last day to answer, the soonest first. In a wide window a line marks the open one | Native list |
| `Message` | One message | Who it is from, the last day, what they say, what the user needs to know, the answers, and what happens without one. Afterwards it shows what came of the answer. In a small window it is a page of its own | `Card`, `AnswerGroup`, `DelegateButton` |

`Known` says what the user has learned about a player, and how much they trust the user. It starts with "You don't know Pavio well yet".

Leaving messages unanswered can't be undone, so it is a `Question`.

## Messages

| Component | Use it for | Rules | Built on |
|---|---|---|---|
| `Banner` | A lasting message about the page | One at a time. Kinds: note, warning, error | Ours |
| `Confirmation` | Something worked | Stays until the user acts or leaves. Can offer Undo | Ours |
| `Progress` | Anything over a second | Names the step | Radix Progress |
| `EmptyState` | Nothing yet, or no results | Says why and what to do next | Ours |
| `LoadingState` | Data on its way | Keeps the final layout | Ours |
| `ErrorState` | Something failed | Says what is safe, and offers to try again | Ours |

Every card and table has all three of the last ones.

## Not designed yet

The 2D map and the weekly planner's editor get their design with their own screens.

## Pictures

### Buttons and choices

![Buttons and choices, dark](mockups/buttons-dark.webp)
![Buttons and choices, light](mockups/buttons-light.webp)

### Fields

![Fields, selectors and comboboxes, dark](mockups/fields-dark.webp)
![Fields, selectors and comboboxes, light](mockups/fields-light.webp)

### Cards and game data

![Cards and game data, dark](mockups/cards-dark.webp)
![Cards and game data, light](mockups/cards-light.webp)

### Tables

![Tables, dark](mockups/tables-dark.webp)
![Tables, light](mockups/tables-light.webp)
![A table on a phone, dark](mockups/phone-list-dark.webp)
![A table on a phone, light](mockups/phone-list-light.webp)
![Filters on a phone, dark](mockups/phone-filters-dark.webp)
![Filters on a phone, light](mockups/phone-filters-light.webp)

### Start, saves and settings

![Steps, settings, saves and their errors, dark](mockups/setup-dark.webp)
![Steps, settings, saves and their errors, light](mockups/setup-light.webp)

### Navigation, dialogs and messages

![Navigation, dialogs and messages, dark](mockups/navigation-dark.webp)
![Navigation, dialogs and messages, light](mockups/navigation-light.webp)
