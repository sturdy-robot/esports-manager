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
- Shared components are built on [React Aria](https://react-aria.adobe.com/), which supplies keyboard and screen-reader behaviour, including for tables. Screens use our components, not raw ones.
- Every spec with a screen describes its keyboard path and what a screen reader announces.

## Alternatives

- **Radix.** The previous choice. It has no table or grid component, and this game needs those most.
- **Our own components from scratch.** Keyboard and screen-reader behaviour is hard to get right.

## Consequences

Mockups must show focus, enlarged text and non-colour cues before we build a screen.

## Enforcement

- axe runs on every screen in E2E tests.
- Each screen has a test that completes its main task with the keyboard only.
- A test checks contrast for every text and background pair in the design tokens.
- Automated checks find only part of the problems, so we also test with a screen reader before each release. That step is manual.
