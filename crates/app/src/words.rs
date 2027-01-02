// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The words of the domain that screens show and send back.

use serde::{Deserialize, Serialize};
use specta::Type;

/// Makes a word of the domain readable for the screens.
macro_rules! word {
    ($(#[$about:meta])* $name:ident { $($(#[$one:meta])* $variant:ident),+ $(,)? }) => {
        $(#[$about])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
        #[serde(rename_all = "kebab-case")]
        pub enum $name { $($(#[$one])* $variant),+ }

        impl From<domain::$name> for $name {
            fn from(word: domain::$name) -> Self {
                match word { $(domain::$name::$variant => Self::$variant),+ }
            }
        }
    };
}

word! {
    /// What a talk is about.
    Topic {
        /// The team keeps losing.
        LosingStreak,
        /// The team beat a much better one.
        SurpriseWin,
        /// A rival provoked the player.
        Provoked,
        /// The same, and it hurt them.
        HurtByRival,
    }
}

word! {
    /// How the user talks to a player.
    Approach {
        /// Lets them speak.
        Listen,
        /// Lifts them up.
        Encourage,
        /// Says what is wrong.
        BeDirect,
        /// Asks for more.
        DemandMore,
    }
}

word! {
    /// How a talk ended, from the best to the worst.
    Outcome {
        /// It was what they needed.
        Great,
        /// It helped.
        Good,
        /// It didn't help.
        Cold,
        /// It made things worse.
        Bad,
        /// The user never answered.
        Ignored,
    }
}

word! {
    /// How a player takes it when a rival provokes them.
    Reaction {
        /// They want to win even more.
        Motivated,
        /// They don't care.
        Unmoved,
        /// It hurts them.
        Hurt,
    }
}

word! {
    /// What the user thinks of a player who provoked a rival.
    Stand {
        /// That they are right.
        Back,
        /// That they have to stop for a while.
        ToneDown,
    }
}

word! {
    /// How much a player trusts the user, from the least to the most.
    TrustStep {
        /// Not at all.
        None,
        /// Hardly.
        Doubts,
        /// As much as anyone at first.
        Some,
        /// More than at first.
        Good,
        /// Completely.
        Full,
    }
}

word! {
    /// Something that the user learned about a player.
    Description {
        /// Wants to get far.
        Ambitious,
        /// Takes things as they come.
        EasyGoing,
        /// Wants to stay.
        Loyal,
        /// Looks around for other teams.
        Restless,
        /// Gets angry quickly.
        HotHeaded,
        /// Hardly ever gets angry.
        Calm,
        /// Works without being told.
        HardWorking,
        /// Works only when told.
        LaidBack,
        /// Thinks a lot of themselves.
        Proud,
        /// Thinks little of themselves.
        Modest,
        /// Likes being with others.
        TeamPlayer,
        /// Likes being alone.
        Reserved,
    }
}

impl From<Stand> for domain::Stand {
    fn from(stand: Stand) -> Self {
        match stand {
            Stand::Back => Self::Back,
            Stand::ToneDown => Self::ToneDown,
        }
    }
}

impl From<Approach> for domain::Approach {
    fn from(approach: Approach) -> Self {
        match approach {
            Approach::Listen => Self::Listen,
            Approach::Encourage => Self::Encourage,
            Approach::BeDirect => Self::BeDirect,
            Approach::DemandMore => Self::DemandMore,
        }
    }
}
