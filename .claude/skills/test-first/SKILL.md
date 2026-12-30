---
# SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
# SPDX-License-Identifier: GPL-3.0-or-later
name: test-first
description: Build a feature or fix a bug test-first in eSports Manager. Use at the start of any behaviour change.
---

# Test first

1. Find the scenario in [docs/specs/](../../../docs/specs/README.md). For a bug with no scenario, add one.
2. Pick the level from "Tests" in [CONTRIBUTING.md](../../../CONTRIBUTING.md). Use the lowest level that can show the behaviour.
3. Write one test with its `spec:` comment. Run it and read the failure. It must fail for the reason you expect.
4. Write the smallest code that passes.
5. Clean up with the tests green.
6. Repeat for the next scenario.
7. Run `just mutants` before the pull request. For each change that no test noticed, add a test or remove the code.
