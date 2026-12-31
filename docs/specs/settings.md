<!--
SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>

SPDX-License-Identifier: GPL-3.0-or-later
-->

# Settings

- **Prefix:** `SETT`
- **Status:** Accepted

## Summary

How the user fits the game to themselves. The main menu and the sidebar open the same settings.

## Rules

- A setting applies at once. There is no button to save settings.
- Settings belong to the user, not to a career. They are in the `data` folder of [ADR 0009](../adr/0009-portable-data-folder.md), so they move with the game.
- The file is `settings.ron`, which people can read and edit. A missing setting has its default, and one the game doesn't know is ignored.
- A file with a value the game doesn't know, such as `theme: purple`, counts as broken (SETT-005). So does one from a newer version with a new choice. The user then chooses again, or repairs the file that the game kept.
- The game never writes down what the system answered. A user who chose no language gets the language of each computer they play on.
- If a choice can't be saved, it still counts until the game closes. The game says why and offers to try again.
- A setting never changes a result. Two users with the same save and the same choices get the same season.

| Tab | Setting | Choices | Default |
|---|---|---|---|
| General | Language | Every language the game or an installed world has | The system's |
| General | Theme | System, light, dark | System |
| General | OVR colours | Coloured numbers, coloured tiles | Coloured numbers |
| General | Commentary | Every moment, highlights, result only | Highlights |
| General | Speed | Slow, normal, fast | Normal |
| General | Time to pick or ban | 30 seconds, 60 seconds, off | 30 seconds |
| General | Words next to icons: roles | On, off | On |
| General | Words next to icons: champion classes | On, off | On |
| General | Words next to icons: champion mastery | On, off | On |
| General | Words next to icons: morale, form and performance | On, off | Off |
| General | Words next to icons: activities | On, off | On |
| Accessibility | Text size | 100%, 125%, 150%, 200% | 100% |
| Accessibility | Contrast | System, higher | System |
| Accessibility | Motion | System, less | System |
| Accessibility | Commentary for screen readers | At the match speed, slower, only when asked | At the match speed |

- "Time to pick or ban" is the user's limit in the [draft](draft.md). Some people need longer to read, choose or press, so it can always be turned off.
- "Words next to icons" is for tables, lists and cards. The page of one player or champion always has the words.
- "OVR colours" changes every player's OVR in the game at once. The [design language](../design/README.md#colour) has the colours.
- With the words on or off, every icon still shows its name on hover, on focus and on a long press. The Mid icon says "Mid", for example. Screen readers always say the name.
- Each genre crate says which icon groups it has, so an FPS has its own switches.
- The theme button in the top bar changes the same setting as the Theme row.
- The **Files** tab shows the data folder, the saves, the installed worlds, the version, the licences and the [bug report](bug-report.md). It can open or move the folder, import a save, and install or remove a world.
- A world that a career uses can't be removed until the user deletes that career.
- Moving the data folder copies everything, checks the copy, and only then uses the new place. If it fails, the old folder stays in use.
- On Android and iOS the folder can't be moved, so the tab offers import and export only.
- During a career, the settings page also has **Save game** and **Main menu**.

### Ownership

`app` owns settings and their defaults. `src` only shows them.

## Moddable data

A world can add languages. It can't change the user's settings.

## Screens

The [design language](../design/README.md#settings) has the pictures. In compact, Settings is under "More".

## Scenarios

### SETT-001: A setting survives a restart

- **Given** the user chose the light theme
- **When** they close the game and open it again
- **Then** the theme is light

### SETT-002: Settings don't change results

- **Given** two copies of the same save, one at slow speed with every moment and one with the result only
- **When** both play the same match with the same choices
- **Then** the result is the same

### SETT-003: A world in use stays

- **Given** a career that uses an installed world
- **When** the user tries to remove that world
- **Then** the game refuses, and names the career

### SETT-004: A failed move changes nothing

- **Given** a new place for the data folder that is too small
- **When** the user moves the folder there
- **Then** the game says why it failed, and keeps using the old folder with every save in it

### SETT-005: Broken settings don't stop the game

- **Given** a settings file that can't be read
- **When** the game starts
- **Then** it uses the defaults, says so, and keeps the broken file under another name

### SETT-006: An icon keeps its name without the word

- **Given** the user turned off the words for roles
- **When** they point at the Mid icon in the champion list
- **Then** a tooltip says "Mid"

### SETT-007: The user chooses how OVR is coloured

- **Given** the user chose coloured tiles
- **When** they open any page with a player's OVR
- **Then** the OVR is on a coloured tile, and the number is the same

## Open questions

None.
