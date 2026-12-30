---
# SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
# SPDX-License-Identifier: GPL-3.0-or-later
name: react
description: Write or review React and TypeScript in eSports Manager. Use for any change under src/ or e2e/.
---

# React and TypeScript

1. Read "TypeScript and React" and "Every screen" in [CONTRIBUTING.md](../../../CONTRIBUTING.md).
2. Find the approved mockups in the spec, wide and compact. If there are none, stop and ask for them.
3. Look in `src/components/ui/` before you write a control.
4. If the screen needs a number that Rust doesn't send, add it to the Rust view. Don't compute it in React.
5. Put behaviour in a hook or a function in `src/lib/`, and test it there.
6. Look at the screen yourself at desktop and phone size. The checks can't see everything.
7. Run `just frontend` and `just e2e`.
