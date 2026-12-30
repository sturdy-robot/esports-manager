---
# SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
# SPDX-License-Identifier: GPL-3.0-or-later
name: text-and-accessibility
description: Add or change text, a control or a screen in eSports Manager so it is translated and accessible. Use for every user-visible string, focus, contrast or screen-reader question.
---

# Text and accessibility

1. Read [ADR 0006](../../../docs/adr/0006-i18n.md) and [ADR 0007](../../../docs/adr/0007-accessibility.md).
2. Add each message to every folder in `locales/`. Write Portuguese that a Brazilian player would say, not a word-for-word translation.
3. Don't build a sentence from pieces. Use one message with values, and Fluent's selectors for plural and gender.
4. Walk through the screen with the keyboard alone. Check that the focus is visible on every stop.
5. For each colour, name the second cue that says the same thing.
6. Add the screen to `e2e/` with every helper from `e2e/checks.ts`.
7. Run `just repo`, `just frontend` and `just e2e`.
