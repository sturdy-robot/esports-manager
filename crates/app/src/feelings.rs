// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! How every player feels while a day goes by.

use std::collections::BTreeMap;

use domain::{Chance, Date, Morale, Outcome, PlayerId, Reaction, Stand, Trust};
use moba::LineUp;
use rand::Rng;

use crate::{BrokenSave, Save, Step};

/// The morale and the trust of every player, and what the day changed.
pub(crate) struct Feelings {
    morale: Changing<Morale>,
    trust: Changing<Trust>,
}

/// Something that each player has. Someone who isn't listed has the usual value.
struct Changing<T> {
    usual: T,
    before: BTreeMap<PlayerId, T>,
    now: BTreeMap<PlayerId, T>,
}

impl<T: Copy + PartialEq> Changing<T> {
    fn new(usual: T, before: BTreeMap<PlayerId, T>) -> Self {
        Self {
            usual,
            now: before.clone(),
            before,
        }
    }

    fn now(&self, player: &PlayerId) -> T {
        self.now.get(player).copied().unwrap_or(self.usual)
    }

    fn change(&mut self, player: &PlayerId, change: impl FnOnce(T) -> T) {
        self.now.insert(player.clone(), change(self.now(player)));
    }

    fn change_all(&mut self, change: impl Fn(T) -> T) {
        for value in self.now.values_mut() {
            *value = change(*value);
        }
    }

    /// Everyone whose value isn't what it was.
    fn changed(self) -> BTreeMap<PlayerId, T> {
        let Self {
            usual,
            before,
            mut now,
        } = self;
        now.retain(|player, value| before.get(player).unwrap_or(&usual) != value);
        now
    }
}

impl Feelings {
    pub(crate) fn read(save: &mut dyn Save) -> Result<Self, BrokenSave> {
        Ok(Self {
            morale: Changing::new(Morale::OKAY, save.morale()?),
            trust: Changing::new(Trust::START, save.trust()?),
        })
    }

    /// The morale with which a player began the day.
    pub(crate) fn this_morning(&self, player: &PlayerId) -> Morale {
        morale_of(&self.morale.before, player)
    }

    pub(crate) fn trust_of(&self, player: &PlayerId) -> Trust {
        self.trust.now(player)
    }

    /// What a match changes for everyone in both teams. `chance` is how often
    /// the winners win a game.
    pub(crate) fn after_match(
        &mut self,
        won: &LineUp<'_>,
        lost: &LineUp<'_>,
        chance: Chance,
        random: &mut impl Rng,
    ) {
        for member in won.members() {
            let after = |morale: Morale| morale.after_win(chance, random);
            self.morale.change(member.id, after);
        }
        for member in lost.members() {
            let after = |morale: Morale| morale.after_loss(chance.against(), random);
            self.morale.change(member.id, after);
        }
    }

    /// What it changes when a rival provokes a player.
    pub(crate) fn after_taunt(
        &mut self,
        player: &PlayerId,
        reaction: Reaction,
        random: &mut impl Rng,
    ) {
        let after = |morale| reaction.morale(morale, random);
        self.morale.change(player, after);
    }

    /// What it changes when the coach says what they think of a provocation.
    pub(crate) fn after_stand(&mut self, player: &PlayerId, stand: Stand, random: &mut impl Rng) {
        let after = |morale| stand.morale(morale, random);
        self.morale.change(player, after);
    }

    /// What a talk with the coach changes.
    pub(crate) fn after_talk(
        &mut self,
        player: &PlayerId,
        outcome: Outcome,
        random: &mut impl Rng,
    ) {
        self.morale
            .change(player, |morale| outcome.morale(morale, random));
        self.trust
            .change(player, |trust| outcome.trust(trust, random));
    }

    /// The night before the next day.
    pub(crate) fn sleep(&mut self, tomorrow: Date) {
        self.morale.change_all(Morale::next_day);
        if tomorrow.day() == 1 {
            self.trust.change_all(Trust::next_month);
        }
    }

    /// A step to this day that changes only how the players feel.
    pub(crate) fn step(self, today: Date) -> Step {
        Step {
            morale: self.morale.changed(),
            trust: self.trust.changed(),
            ..Step::on(today)
        }
    }
}

/// Someone that [`Save::morale`] doesn't list is okay.
pub(crate) fn morale_of(morale: &BTreeMap<PlayerId, Morale>, player: &PlayerId) -> Morale {
    morale.get(player).copied().unwrap_or(Morale::OKAY)
}
