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

### Currency and pay

- The game uses one currency.
- Salaries are always per month, both on screen and when paid.

### Income

- Sponsors, a share of league revenue, prizes, merchandise, streaming and player sales.
- Good results and popular players bring fans and raise the team's reputation. More fans and a better reputation bring better sponsors and sell more merchandise.

### Sponsors

- A sponsor pays every month, with bonuses for reaching goals.
- Some sponsors also demand streaming hours, which compete with practice and rest.
- Missing a demand costs the team money first, and the sponsor if it keeps happening.

### Spending

- Player and staff salaries, transfers and travel.
- One team facility. Its upgrade levels improve practice and recovery.

### Contracts and transfers

- A player's contract has a salary, a length, a release fee, bonuses and a promised role, such as starter.
- Breaking the promised role lowers the player's trust and morale.
- Teams can sign players in the main window between seasons and in the short one between splits.

### Budgets

- Each season the board sets a salary budget and a transfer budget, based on the income it expects.
- The user spends within both. They can ask for more in exchange for tougher goals.

### Running out of money

1. The board warns the user.
2. The board freezes spending.
3. The board fires the user.
4. If the debt continues, the organisation folds. Its players become free agents, and a new organisation buys its place in the league.

This should be rare, but it can happen to any team.

### Measuring balance

- A tool plays whole seasons with the AI running every team, and exports what happened so that we can analyse it. It isn't only for money: it measures match results, player growth and champions too.
- The standard run is ten seasons. The same seed gives the same data.
- We measure before we change a number, and set limits from what we measure. A run that breaks a limit fails.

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

### FIN-004: Salaries are paid by the month

- **Given** a player with a salary of 10,000 per month
- **When** a month's salaries are paid
- **Then** the team's ledger has one entry of -10,000 for that player

### FIN-005: Nobody signs outside a window

- **Given** both transfer windows are closed
- **When** a team tries to sign a player
- **Then** the game refuses and says when the next window opens

### FIN-006: The same seed gives the same economy

- **Given** two ten-season runs with the same seed and packages
- **When** both finish
- **Then** every team's ledger is identical in both

## Open questions

1. **When does each step towards bankruptcy happen?** Recommended: decide after the first ten-season run shows real budgets.
2. **Which limits fail a run?** Recommended: start with salaries staying below income across the league, and about two of 50 teams going bankrupt in ten seasons, then adjust to what we measure.
