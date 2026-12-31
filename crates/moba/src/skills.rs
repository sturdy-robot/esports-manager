// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use domain::GeneralSkills;

/// Every skill of a MOBA player, or one value for each of them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Skills<T> {
    /// The ones that every genre has.
    pub general: GeneralSkills<T>,
    /// Winning the first minutes against the direct opponent.
    pub laning: T,
    /// Collecting gold from minions.
    pub farming: T,
    /// Reacting in time.
    pub reflexes: T,
    /// Hitting abilities that can miss.
    pub accuracy: T,
    /// Attacking while moving away.
    pub kiting: T,
    /// Standing in the right place in a fight.
    pub positioning: T,
    /// Finding a way when the plan fails.
    pub improvisation: T,
    /// Helping others do their part.
    pub support: T,
    /// Taking dragons, towers and other objectives.
    pub objective_control: T,
    /// Knowing what will happen next on the map.
    pub game_sense: T,
}

impl<T: Copy> Skills<T> {
    /// Every value, always in the same order.
    pub fn values(&self) -> impl Iterator<Item = T> + use<T> {
        self.general.values().into_iter().chain([
            self.laning,
            self.farming,
            self.reflexes,
            self.accuracy,
            self.kiting,
            self.positioning,
            self.improvisation,
            self.support,
            self.objective_control,
            self.game_sense,
        ])
    }
}

impl<T: Copy> Skills<T> {
    /// The same value for every skill.
    #[must_use]
    pub const fn all(value: T) -> Self {
        Self {
            general: GeneralSkills {
                mentality: value,
                focus: value,
                tilt_resistance: value,
                communication: value,
            },
            laning: value,
            farming: value,
            reflexes: value,
            accuracy: value,
            kiting: value,
            positioning: value,
            improvisation: value,
            support: value,
            objective_control: value,
            game_sense: value,
        }
    }
}
