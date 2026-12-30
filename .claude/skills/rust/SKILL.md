---
# SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
# SPDX-License-Identifier: GPL-3.0-or-later
name: rust
description: Write or review Rust in eSports Manager. Use for any change under crates/, src-tauri/ or xtask/, and when a clone, lifetime or error type is in question.
---

# Rust

1. Read the Rust section of [CONTRIBUTING.md](../../../CONTRIBUTING.md).
2. Write down who owns each value before you write the signature.
3. For each `.clone()` in your diff, say why the owner can't lend or give the value. If you can't, remove it.
4. For each `bool` or `Option` pair in a struct, check whether an enum says it better.
5. For code that uses randomness, time or a map, read [ADR 0005](../../../docs/adr/0005-deterministic-simulation.md).
6. Run `just clippy` and `just test-rust`.
