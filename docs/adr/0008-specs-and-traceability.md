<!--
SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>

SPDX-License-Identifier: GPL-3.0-or-later
-->

# 0008. Specs come first and tests point back to them

- **Status:** Accepted
- **Date:** 2026-12-30

## Context

The project drifted before because nobody could look up what had been decided. Most code will be written by agents, which need the decision in the repository and not in a chat.

## Decision

- Every feature has a spec in `docs/specs/` before it has code.
- A spec lists numbered scenarios in Given, When, Then form, such as `SCRIM-004`. Numbers are never reused.
- A spec is **Draft** while under discussion, **Accepted** once the maintainer approves it, and **Implemented** once every scenario has a passing test.
- Each scenario has at least one test with a `spec: SCRIM-004` comment. We write the test first and watch it fail.
- A spec with a screen links its approved mockup.
- When behaviour changes, the spec changes in the same pull request.

## Alternatives

- **Cucumber.** Runs scenarios directly, but adds a layer of glue code to maintain.
- **Specs with no link to tests.** They drift.

## Consequences

Small features take a little longer to start. Anyone can find out what the game should do without reading the code.

## Enforcement

A check fails when an implemented scenario has no test, when a test names a scenario that doesn't exist, or when two scenarios share a number. Review catches a feature with no spec.
