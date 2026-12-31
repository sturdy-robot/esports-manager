<!--
SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>

SPDX-License-Identifier: GPL-3.0-or-later
-->

# Bug report

- **Prefix:** `BUGR`
- **Status:** Accepted

## Summary

How the user reports a bug from inside the game. The game collects what a developer needs, and the user sees all of it before anything is sent. It follows Openfoot Manager's bug report.

## Rules

- **Report a bug** is on the main menu and in the Files tab of the [settings](settings.md).
- It has three steps:
  1. **Describe:** what happened, what the user expected, how to make it happen, and how often. The first two are required.
  2. **Check:** everything in the report, with sizes.
  3. **Send:** the game saves one file and opens a form on GitHub with the answers filled in. The user adds the file to the form and submits it.
- The report has the user's answers, the game's version, the system, the screen size, the language and the recent logs. If the game crashed last time, it has that crash too.
- The save is off by default. The user can add it when a career is open.
- The game removes the user's name, the computer's name and the home folder from the report before the Check step shows it.
- The game sends nothing by itself. The only thing it opens is the form, and only when the user presses the button.
- If the browser doesn't open, the file stays where it was saved, and the user can open the form again.
- On Android and iOS, the system's file picker decides where the file goes.
- Sending a report without a GitHub account needs a server. That can come later, and this way stays for when the server is down.

### Ownership

`app` builds the report and removes personal details. `src-tauri` saves the file and opens the browser.

## Moddable data

None. The report names the installed worlds, because a bug can come from one of them.

## Screens

The [design language](../design/README.md#bug-report) has the pictures. In compact, the report is a full page instead of a dialog.

## Scenarios

### BUGR-001: The user sees everything first

- **Given** a report at the Check step
- **When** the user saves it
- **Then** the file holds what the step listed, and nothing else

### BUGR-002: Personal details stay out

- **Given** logs with the user's name, the computer's name and the home folder
- **When** the game builds a report
- **Then** none of the three is in it

### BUGR-003: The save is a choice

- **Given** an open career
- **When** the user sends a report without changing the save option
- **Then** the save isn't in the file

### BUGR-004: No browser, no lost report

- **Given** a system where the browser can't open
- **When** the user saves a report
- **Then** the file is kept, and the game says where it is

### BUGR-005: Two answers are required

- **Given** a report without what happened
- **When** the user presses Next
- **Then** the game stays on the step and says what is missing

## Open questions

None.
