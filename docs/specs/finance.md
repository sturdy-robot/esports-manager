<!--
SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>

SPDX-License-Identifier: GPL-3.0-or-later
-->

# Finance

- **Prefix:** `FIN`
- **Status:** Draft

## Summary

How teams earn, spend and run out of money. Openfoot Manager added its finances piece by piece. Its balance changed from many places, its AI clubs didn't earn like the user's club, and nobody had measured the economy before tuning it. This spec exists so that we don't repeat that.

## Rules

### One set of books

- Every amount that enters or leaves a team is an entry in its ledger, with a date, a reason and an amount.
- A team's balance is the sum of its entries. Nothing else can change it.
- Every team follows the same rules, whether the user or the AI runs it.
- The game never gives a team money to keep it alive.

### Income

- Sponsors, a share of league revenue, prizes, merchandise, streaming and player sales.
- Good results and popular players bring fans and raise the team's reputation. More fans and a better reputation bring better sponsors and sell more merchandise.

### Budgets

- Each season the board sets a salary budget and a transfer budget, based on the income it expects.
- The user spends within both. They can ask for more in exchange for tougher goals.

### Running out of money

1. The board warns the user.
2. The board freezes spending.
3. The board fires the user.
4. If the debt continues, the organisation folds. Its players become free agents, and a new organisation buys its place in the league.

This should be rare, but it can happen to any team.

### Ownership

`domain` owns the ledger, budgets and bankruptcy, which are the same for a 1v1 RTS and a 5v5 FPS. Genre crates never move money.

## Moddable data

Packages define sponsors, prize money and each league's revenue share.

## Screens

None yet. Mockups follow once the design sessions end.

## Scenarios

### FIN-001: The balance is the sum of the ledger

- **Given** any team on any day
- **When** the game adds up every entry in its ledger
- **Then** the total equals the team's balance

### FIN-002: AI teams follow the user's rules

- **Given** two teams in the same state with the same results, one run by the user and one by the AI
- **When** both make the same decisions for a season
- **Then** their ledgers have the same entries

### FIN-003: A folded team leaves its league place to another

- **Given** a team whose debt has continued after the board fired its manager
- **When** the organisation folds
- **Then** its players are free agents, and a new organisation holds its place in the league

## Open questions

1. **How is money shown and paid?** Recommended: one currency, and salaries always per month, both on screen and when paid.
2. **What is a sponsor deal?** Recommended: a monthly payment, bonuses for goals, and demands such as streaming hours.
3. **What is in a player's contract?** Recommended: salary, length, release fee, bonuses and a promised role.
4. **Can teams sign players during a season?** Recommended: a short window between splits, and the main one between seasons.
5. **What do teams spend on?** Recommended: player and staff salaries, transfers, facilities and travel.
6. **How do we know the economy is balanced?** Recommended: an automatic ten-season run with limits that fail the build.
7. **When does each step towards bankruptcy happen?** This depends on the size of real budgets in the ten-season run.
