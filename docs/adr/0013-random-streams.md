<!--
SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>

SPDX-License-Identifier: GPL-3.0-or-later
-->

# 0013. Random numbers from ChaCha8 streams

- **Status:** Accepted
- **Date:** 2027-01-01

## Context

[ADR 0005](0005-deterministic-simulation.md) gives each use of randomness its own stream, from the save's seed and a label. It doesn't say which generator makes the numbers. That choice is permanent, because another generator would give every save other results.

## Decision

- The generator is ChaCha with 8 rounds, from `rand_chacha`. It gives the same numbers on every platform.
- `seed_from_u64` turns the save's seed into the key. The FNV-1a hash of the label picks one of the 2^64 streams that ChaCha has for each key.
- Labels name the use and the thing, such as `draw:tournament:cbloko/cup/regular/1`. The last number there is the season of the career. `deciding:` and the name of a stage draws who starts when teams are tied. `record:` and the id of a match says how its games went, and never who won.
- `app` makes the streams. `domain` and the genres receive one as `&mut impl Rng`.
- We use the shuffles and choices of `rand`, and a test holds the exact result of each.

## Alternatives

- **The standard generator of `rand`.** Its authors can change it in any release.
- **PCG.** It is faster, but has no streams that are independent by design. Random numbers are a small part of a match.
- **Our own shuffle.** The tests already notice a change in the library's.

## Consequences

An upgrade of `rand` that changes a shuffle fails a test. Then we keep the old version, or write that shuffle ourselves.

## Enforcement

- A test holds the first number of a stream, so it also notices a change in `seed_from_u64`. Another holds a whole draw.
- `rand` has no default features here, so its global generator doesn't exist.
