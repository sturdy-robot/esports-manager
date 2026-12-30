<!--
SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>

SPDX-License-Identifier: GPL-3.0-or-later
-->

# Agent instructions

This file is only an index. Every rule lives in a document written for people.

1. Read [CONTRIBUTING.md](CONTRIBUTING.md) before you change code.
2. Read the [ADRs](docs/adr/README.md) for the area you are changing.
3. Find the feature's [spec](docs/specs/README.md). If there isn't one, write it and get it approved before you write code.
4. Search for an existing home for a concept before you add one.
5. Report the real output of the checks you ran, including failures.

## Skills and agents

`.claude/skills/` holds short checklists for common tasks, and `.claude/agents/` holds roles that each own some folders. They only point to the documents above. When you change a rule, change the document. A person can do every task here without them.
