---
# SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
# SPDX-License-Identifier: GPL-3.0-or-later
name: refactor-check
description: Find what to clean up before building a feature in eSports Manager. Use before planning a feature, or when asked about code health or technical debt.
---

# What should we clean up first?

1. Run `just quality`.
2. Keep only the files the coming feature will touch. The rest can wait.
3. Read each one and name the actual problem: two jobs in one file, a rule with two homes, or an interface that leaks details. A long file that does one job is fine.
4. Suggest at most three refactors, with the reason and the size of each.
5. Do each one in its own commit, with no change in behaviour and no edited tests.
