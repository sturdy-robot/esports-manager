<!--
SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>

SPDX-License-Identifier: GPL-3.0-or-later
-->

# Contributing to eSports Manager

This file says how we work. The reasons behind the structure are in the [ADRs](docs/adr/README.md), and what each feature must do is in the [specs](docs/specs/README.md). If a rule isn't in one of those places, it isn't a rule.

Many changes here are written with AI agents. The code must still be easy for a person to change without one, so agent files only point to these documents.

> The project is restarting. A few checks arrive with the first code they apply to: migration tests with saves, the generated package reference with packages, same-seed tests with the first simulation, and the data-folder checks with that feature.

## How a change happens

1. **Plan.** Find or write the spec, and get it approved. A structural change also needs an ADR.
2. **Test.** Write a test for each scenario, and watch it fail.
3. **Build.** Write the smallest code that passes, then clean it up.
4. **Check.** Run `just check` as you work and `just check-all` before you open a pull request. CI runs the same recipes.
5. **Open a pull request** to `develop`, linking the spec.

A bug fix starts with a test that reproduces the bug.

## How we write code

A rule counts when a tool can fail the build for breaking it. Where no tool can judge, the rule says **review**.

### One reason to change

A module does one job, and things that change together live together. If you need "and" to describe a file, split it.

- *Example:* booking a scrim, playing it and paying for travel are three modules.
- *Check:* limits of 400 lines per file, 60 lines per function and 15 for complexity, plus 4 levels of nesting in Rust. Tests are exempt from the file limit.

### Dependencies point inward

Game rules don't know about SQLite, Tauri or React. The inner layer declares a trait for what it needs, and an outer layer implements it. See [ADR 0001](docs/adr/0001-layers-and-crate-boundaries.md).

```rust
// app: says what it needs
pub trait ScrimCalendar {
    fn is_free(&self, team: TeamId, slot: Slot) -> Result<bool, StorageError>;
}
// db: decides how
impl ScrimCalendar for SqliteSave { /* ... */ }
```

- Keep traits small, with only what one caller needs. Don't add a trait with one implementation unless it crosses a layer or a test needs it.
- *Check:* the crate dependency test.

### One home for each fact

Search before you write. When two places need the same rule, move it to the innermost crate both can use.

- *Example:* Rust calculates a player's overall. React shows the number it receives.
- *Check:* duplicate-code detection, TypeScript types generated from Rust, and a package reference generated from the same types.

### Small interface, hidden details

Callers should need to know very little. Keep fields private and expose what a caller wants to do, not how it is stored.

- *Example:* `schedule.book(scrim)` returns an error on a clash. The caller doesn't check the slots first.
- *Check:* a lint for unreachable public items. The shape of an interface is **review**.

### Fail early and clearly

Check input once, where it enters, and turn it into a type that can't be wrong. After that, trust the type.

```rust
pub struct Stamina(u8);

impl Stamina {
    pub fn new(value: u8) -> Result<Self, OutOfRange> {
        if value <= 100 { Ok(Self(value)) } else { Err(OutOfRange { value, max: 100 }) }
    }
}
```

- Never guess a missing value, and never swallow an error.
- *Check:* `unwrap`, `expect` and `panic!` are banned outside tests. So are catch-all `match` arms on enums.

### Composition over inheritance

Build behaviour from small parts passed in. In React, compose components and hooks instead of adding flags to one large component.

- *Example:* `<PlayerCard><MoraleBadge /></PlayerCard>`, not `<PlayerCard showMorale compact />`.
- *Check:* **review**, helped by the complexity limits.

## Rust

We follow [Rust Design Patterns](https://rust-unofficial.github.io/patterns/intro.html).

- **Borrow to read, take ownership to keep.** A function that only looks takes `&T`, `&str` or `&[T]`. One that stores the value takes `T`.
- **A clone needs a reason.** If you clone to satisfy the borrow checker, first look at who should own the value. Derive `Clone` and `Copy` only where they are used.
- **Make wrong states impossible.** Use an enum with data instead of several flags, and a separate type for each kind of id.
- **Use iterators** rather than indexes, and don't collect just to loop again.
- **Implement standard traits** such as `From`, `TryFrom`, `Display`, `FromStr` and `Iterator` instead of inventing methods for the same thing.
- **Each crate has its own error enum.** Errors that reach the user carry a message id, not a sentence.
- **No `unsafe`.**

```rust
// Not this: four combinations, and two make no sense
struct Contract { signed: bool, expired: bool }

// This
enum Contract { Offered(Offer), Active(Terms), Expired(Terms) }
```

*Check:* `rustfmt`, and Clippy with pedantic lints as errors, which catch arguments taken by value for no reason. The `redundant_clone` lint is turned on separately. Whether a clone could be designed away is **review**.

## TypeScript and React

- **Strict mode.** No `any`, no `!` and no type assertions that hide a mistake.
- **Model states as unions,** such as `{ status: "loading" } | { status: "ready"; roster: RosterView }`.
- **Small components.** Move behaviour into hooks and pure functions that can be tested without a screen.
- **Don't store what you can derive,** and don't use an effect to keep two states in step.
- **Backend data** goes through one query hook per view. There is no global copy of the game.
- **Use our components and design tokens,** never raw colours.

*Check:* the TypeScript compiler, Biome, and a tool that fails on unused files, exports and packages.

## Every screen

None of these is a later step. A screen isn't finished until all of them pass.

- Every string is a message, in English and Brazilian Portuguese. See [ADR 0006](docs/adr/0006-i18n.md).
- Every screen works with a keyboard and a screen reader. See [ADR 0007](docs/adr/0007-accessibility.md).
- Every screen has a wide and a compact design, and works by touch. See [ADR 0010](docs/adr/0010-desktop-and-mobile.md).
- Mockups come before screens, and use the shared design language.

*Check:* message coverage, the pseudo-locale, axe, contrast, keyboard-only and touch-size tests.

## Tests

- **Game rules** get fast unit tests, plus property tests for anything with ranges or formulas.
- **Use cases** are tested through `app` with in-memory storage.
- **Storage and packages** are tested against real files.
- **Main user journeys** are tested end to end, in a browser and in the real desktop app.
- Test what the code does, not how. A refactor shouldn't break a test.

*Check:* line coverage of at least 90% for `domain`, genre crates and `app`, 80% for `packages`, `db` and frontend logic, and 60% for the CLI and desktop app. Coverage only shows that a line ran, so mutation testing also changes the code you touched and fails if no test notices.

## Finding what to refactor

`just quality` reports complexity, duplication, file size and coverage, worst first. Run it before you plan a feature, and clean up the area you are about to change before you add to it. Refactors go in their own commits.

A limit can be wrong. Change it in a pull request that says why. Don't work around it.

## Setup

Install these once:

- [rustup](https://rustup.rs/), [Node.js](https://nodejs.org/) (the version in `.node-version`), [pnpm](https://pnpm.io/) and [just](https://just.systems/)
- the [Tauri prerequisites](https://tauri.app/start/prerequisites/) for your system
- `cargo install --locked cargo-llvm-cov cargo-mutants cargo-deny cargo-machete tauri-driver` and `pipx install reuse`
- an [Android NDK](https://developer.android.com/ndk/downloads), with its folder in `ANDROID_NDK_HOME`, to check that the game compiles for phones
- on Linux, WebKitWebDriver and `xvfb-run` for the desktop smoke test

Then:

```bash
just install                            # frontend packages
pnpm exec playwright install chromium   # browser for the E2E tests
just dev                                # run the game
just test                               # fast tests
just check                              # every quick gate
just check-all                          # those, the desktop smoke test and mutation tests
just quality                            # what to refactor first
```

`just` lists the rest. `src/bindings.ts` is generated, so run `just bindings` after you change a command or view.

## Commits, branches and licences

- Commits and pull request titles follow [Conventional Commits](https://www.conventionalcommits.org/), for example `feat(moba): add ban order`.
- Branch from `develop` with a name like `feat/scrim-booking`. A maintainer approves every pull request.
- Everything is GPL-3.0-or-later. Every file starts with an SPDX header, and `REUSE.toml` lists the files that can't hold one.
- Contribute only your own work or work with a compatible licence. Don't add real teams, players, champions or logos.

## Contact

Use [issues](https://github.com/esports-manager/esports-manager/issues) for bugs and ideas, and [discussions](https://github.com/esports-manager/esports-manager/discussions) for questions. Send security reports to admin@esportsmanager.net, not to a public issue. We follow our [Code of Conduct](CODE_OF_CONDUCT.md).
