# SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
#
# SPDX-License-Identifier: GPL-3.0-or-later

# `just check` runs every gate, and CI runs the same recipes.

set shell := ["bash", "-euo", "pipefail", "-c"]

# What `mutants` compares with.
base := "origin/develop"

# One part of the browser tests (1/4 to 4/4) or the mutation tests (0/4 to 3/4).
# GitHub runs the parts side by side. Empty runs everything.
part := ""
shard := if part == "" { "" } else { "--shard " + part }

default:
    @just --list

# Every gate. The groups run side by side.
[parallel]
check: rust frontend e2e reuse

# Every gate, and then the two slow ones.
check-all: check smoke mutants

# Cargo commands share one build lock, so these run in order.
rust: fmt-check clippy repo coverage android deny machete

[parallel]
frontend: typecheck lint knip duplicates unit

install:
    pnpm install --frozen-lockfile

# Optional checks before each commit.
hooks:
    pnpm exec lefthook install

dev:
    pnpm tauri dev

fmt:
    cargo fmt --all
    pnpm exec biome check --write .

# Rewrites src/bindings.ts after a command or view changes.
bindings:
    UPDATE_BINDINGS=1 cargo test --locked -p esports-manager typescript_bindings

# Fast test run.
[parallel]
test: test-rust unit

test-rust:
    mkdir -p dist
    cargo test --workspace --locked --no-fail-fast

fmt-check:
    cargo fmt --all --check

clippy:
    mkdir -p dist
    cargo clippy --workspace --all-targets --locked -- -D warnings

# Layers, forbidden text, file size, messages, spec links and Markdown links.
repo:
    cargo xtask check

# Runs the Rust tests and checks each crate's minimum in quality.toml.
coverage:
    mkdir -p dist
    cargo llvm-cov clean --workspace  # or deleted files stay in the report
    cargo llvm-cov --workspace --exclude xtask --locked --json --summary-only --output-path target/coverage.json
    cargo test --locked -p xtask
    cargo xtask coverage target/coverage.json

# The crates that a phone also needs.
phone := "-p app -p domain -p moba -p packages -p db -p data-folder"

# The oldest Android that Tauri supports, as an API level.
android := "24"

# The folder of the Android NDK.
ndk := env("ANDROID_NDK_HOME", "")

# The shared crates compile for Android (ADR 0010). SQLite is C, so this needs
# the Android NDK.
android:
    #!/usr/bin/env bash
    set -euo pipefail
    tools=("{{ ndk }}"/toolchains/llvm/prebuilt/*/bin)
    [ -d "${tools[0]}" ] || { echo "Set ANDROID_NDK_HOME to the folder of an Android NDK."; exit 1; }
    export CC_aarch64_linux_android="${tools[0]}/aarch64-linux-android{{ android }}-clang"
    export AR_aarch64_linux_android="${tools[0]}/llvm-ar"
    cargo check --locked --lib {{ phone }} --target aarch64-linux-android

# The same for iOS. Only a Mac has the tools.
ios:
    cargo check --locked --lib {{ phone }} --target aarch64-apple-ios

deny:
    cargo deny --locked check

machete:
    cargo machete

typecheck:
    pnpm exec tsc

lint:
    pnpm exec biome ci --error-on-warnings .

knip:
    pnpm exec knip

duplicates:
    pnpm exec jscpd

unit:
    pnpm exec vitest run --coverage

# First run: `pnpm exec playwright install chromium`.
e2e:
    pnpm exec playwright test {{shard}}

reuse:
    reuse lint

# Starts the real desktop app and reads its screen.
smoke:
    pnpm tauri build --debug --no-bundle
    {{ if os() == "linux" { "env -u WAYLAND_DISPLAY GDK_BACKEND=x11 xvfb-run -a node smoke/app.smoke.ts" } else { "node smoke/app.smoke.ts" } }}

# It builds a copy, which can be too big for a /tmp kept in memory.
# Changes the code you touched and fails if no test notices.
mutants:
    mkdir -p target/mutants dist
    git diff "$(git merge-base {{base}} HEAD)" > target/changes.diff
    TMPDIR="$PWD/target/mutants" cargo mutants --workspace --in-diff target/changes.diff {{shard}}

mutants-all:
    mkdir -p target/mutants dist
    TMPDIR="$PWD/target/mutants" cargo mutants --workspace

# Where to refactor first. Run it before you plan a feature.
quality: coverage
    cargo xtask quality target/coverage.json
    pnpm exec jscpd --complexity
    pnpm exec jscpd --similarity --threshold 100
