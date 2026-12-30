<!--
SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>

SPDX-License-Identifier: GPL-3.0-or-later
-->

# 0010. Designed for desktop and mobile

- **Status:** Accepted
- **Date:** 2026-12-30

## Context

We want Android and iOS builds early. A dense desktop table doesn't become usable on a phone by shrinking it, and adding mobile late would mean redesigning every screen.

## Decision

- **Every screen has two designs, wide and compact.** Compact may have a different layout, order and navigation. It must offer every action and every fact that wide does.
- Both get a mockup, and both are approved before the screen is built.
- **The two share everything except layout:** the same query, messages, components and rules. A screen picks its layout from the space it has, not from the device's name. A narrow desktop window therefore gets the compact layout.
- Compact works at 320 pixels wide, in portrait and landscape. A wide table becomes a list with a detail page. It isn't scrolled sideways.
- **Touch works everywhere.** Targets are at least 44 by 44 pixels, and nothing depends on hovering, right-clicking or dragging.
- Screens stay clear of notches and the on-screen keyboard.
- **Closing the app at any moment is safe,** because phones stop apps in the background. Finished turns are already saved (ADR 0004), and a match resumes from its decisions (ADR 0005).
- The CLI is desktop only.

## Alternatives

- **One layout that stretches.** Less work, but either desktop loses density or phones get tiny tables.
- **Separate mobile screens with their own logic.** They would drift apart.

## Consequences

Each screen costs a second design and a second set of tests. Mobile performance limits how long a turn may take, so benchmarks need a phone-sized budget.

## Enforcement

- The shared Rust crates must compile for Android and iOS on every pull request. Once `db` includes SQLite, which is C code, that check needs the Android NDK, and iOS moves to a macOS job.
- E2E tests run every screen at desktop, phone and 320-pixel sizes, and fail on sideways scrolling, cut-off text or small touch targets.
- Real Android and iOS builds run in CI once there is a screen worth playing.
- Only review can tell whether compact is missing something that wide has.
