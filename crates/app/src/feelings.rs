// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! How every player feels while a day goes by.

use std::collections::BTreeMap;

use domain::{Chance, Morale, PlayerId};
use moba::LineUp;

use crate::{BrokenSave, Save};

/// The morale of every player, and what the day changed.
pub(crate) struct Feelings {
    before: BTreeMap<PlayerId, Morale>,
    now: BTreeMap<PlayerId, Morale>,
}

impl Feelings {
    pub(crate) fn read(save: &mut dyn Save) -> Result<Self, BrokenSave> {
        let before = save.morale()?;
        Ok(Self {
            now: before.clone(),
            before,
        })
    }

    /// The morale with which a player began the day.
    pub(crate) fn this_morning(&self, player: &PlayerId) -> Morale {
        morale_of(&self.before, player)
    }

    /// What a match changes for everyone in both teams. `chance` is how often
    /// the winners win a game.
    pub(crate) fn after_match(&mut self, won: &LineUp<'_>, lost: &LineUp<'_>, chance: Chance) {
        for member in won.members() {
            self.change(member.id, |morale| morale.after_win(chance));
        }
        for member in lost.members() {
            self.change(member.id, |morale| morale.after_loss(chance.against()));
        }
    }

    fn change(&mut self, player: &PlayerId, change: impl FnOnce(Morale) -> Morale) {
        let morale = change(morale_of(&self.now, player));
        self.now.insert(player.clone(), morale);
    }

    /// The night before the next day.
    pub(crate) fn sleep(&mut self) {
        for morale in self.now.values_mut() {
            *morale = morale.next_day();
        }
    }

    /// Everyone whose morale isn't what it was.
    pub(crate) fn changed(self) -> BTreeMap<PlayerId, Morale> {
        let Self { before, mut now } = self;
        now.retain(|player, morale| morale_of(&before, player) != *morale);
        now
    }
}

/// Someone that [`Save::morale`] doesn't list is okay.
pub(crate) fn morale_of(morale: &BTreeMap<PlayerId, Morale>, player: &PlayerId) -> Morale {
    morale.get(player).copied().unwrap_or(Morale::OKAY)
}
