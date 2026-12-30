---
# SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
# SPDX-License-Identifier: GPL-3.0-or-later
name: write-spec
description: Write or change a feature spec for eSports Manager. Use when a feature has no spec, when a design session ends, or when behaviour changes.
---

# Write a spec

1. Read [ADR 0008](../../../docs/adr/0008-specs-and-traceability.md) and copy [the template](../../../docs/specs/TEMPLATE.md).
2. Choose an unused prefix from the index in [docs/specs/](../../../docs/specs/README.md), and add your spec to it.
3. Write the rules with real numbers. "Morale drops" is not a rule. "Morale drops by 3" is.
4. Write a scenario for each rule, its limits, and what happens when the input is wrong.
5. Put every undecided point in "Open questions" with a recommendation. Don't decide it silently.
6. Leave the status at Draft. Only the maintainer accepts a spec.
7. Run `just repo`.
