<!--
SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>

SPDX-License-Identifier: GPL-3.0-or-later
-->

# Design language

- **Status:** Accepted on 2026-12-30.
- **Mockups:** the pictures here are the approved ones.
- **Components:** [components.md](components.md).

## Principles

1. **Dense but calm.** Tables and facts stay on screen. Greys carry them, and corners are square.
2. **Cyan means you can act.** It marks buttons, links and the current item, and nothing else.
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
- **Morale is the only coloured scale.** From very high to very low, its tiles are `#4fc37a`, `#b4cf4a`, `#f2cf4a`, `#f0964a` and `#ee6a62`, with an arrow in `#14161a`, in both themes. The arrow turns from up to down, so the scale also reads without colour.
- Team crests keep their own colours.

## Type

One family, **Geist**, in weights 400, 500 and 600. The game works offline, so the font ships with it, under the OFL-1.1 licence. It covers Latin, Vietnamese and Cyrillic. Other scripts use the system font.

| Size / line | Use |
|---|---|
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
- An icon alone has a name. It shows on hover, focus and a long press, and screen readers say it.
- Packages supply team crests. A team without one gets an empty square.

| Group | Icons |
|---|---|
| Activities | Scrim, strategy, review, practice, solo queue, stream, rest, match |
| MOBA roles | Top, jungle, mid, bot, support |
| Places | Home, inbox, news, squad, practice plan, staff, talent, transfers, leagues, finances |
| Answers | Listen, encourage, be direct, demand more |
| Actions | Continue, talk, contract, edit, skip, release, compare, filter, add, done, close, retry, more |
| Signals | Warning, help, locked |

## Layout

- **Wide:** a sidebar that collapses to icons, a top bar with the team, search, theme and **Continue**, then the page.
- **Compact:** a bottom bar with five places, and **Continue** above it.
- A component measures its own container, in rem. Larger text therefore switches to the smaller layout sooner, and nothing gets cut.
- With very large text, the bottom bar shows the word only for the current place.

## Words

- Buttons are verbs: "Prepare", "Release Pavio". The button that ends the turn is always "Continue".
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
