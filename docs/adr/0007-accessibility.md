<!--
SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>

SPDX-License-Identifier: GPL-3.0-or-later
-->

# 0007. Accessible from the first screen

- **Status:** Proposed
- **Date:** 2026-12-30

## Context

Inclusion is a right. Openfoot Manager added accessibility late and paid for it. A management game is mostly tables, charts and long lists, which are hard to use with a screen reader or keyboard unless they are designed for it.

## Decision

- The target is **WCAG 2.2 level AA**.
- Everything works with the keyboard alone, in a sensible order, with a visible focus.
- Everything has a name and role a screen reader can announce. Live commentary is announced at a pace the user controls.
- Colour never carries meaning alone. Ratings, form and team sides also use text, shape or an icon.
- Every chart has the same data as text or a table.
- Text can grow to 200% without losing content. The game follows the system's reduced-motion and contrast settings.
- Nothing requires quick reactions. Any live decision can pause the match.
- Shared components are built on [Radix Primitives](https://www.radix-ui.com/primitives), which supply keyboard and screen-reader behaviour for dialogs, menus, tabs, selects, tooltips and similar controls. Screens use our components, not Radix directly.
- Radix has no table, searchable select or calendar. We build those once, as shared components:
  - **Tables** use native HTML table elements, so screen readers can announce rows and columns. Sortable headers are buttons, and the sorted column is announced.
  - **The searchable select and the calendar** follow the matching [ARIA Authoring Practices](https://www.w3.org/WAI/ARIA/apg/patterns/) patterns.
- Every spec with a screen describes its keyboard path and what a screen reader announces.

## Alternatives

- **React Aria.** It includes tables, a searchable select and a calendar. The maintainer prefers to build on Radix.
- **Every component from scratch.** Keyboard and screen-reader behaviour is hard to get right, so we do it only where Radix has nothing.

## Consequences

Mockups must show focus, enlarged text and non-colour cues before we build a screen. The components Radix lacks are ours to build and keep accessible, and this game uses tables on most screens.

## Enforcement

- A lint bans importing Radix outside the shared components folder.
- The components we build ourselves have their own keyboard and screen-reader role tests.
- axe runs on every screen in E2E tests.
- Each screen has a test that completes its main task with the keyboard only.
- A test checks contrast for every text and background pair in the design tokens.
- Automated checks find only part of the problems, so we also test with a screen reader before each release. That step is manual.
