// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

/// How well someone did in a game, compared with what their job expects. The
/// worst comes first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Mark {
    /// Everything went wrong.
    Terrible,
    /// Less than expected.
    Bad,
    /// As expected.
    Good,
    /// More than expected.
    Awesome,
    /// One of the best of the day.
    Excellent,
    /// It hardly ever happens.
    Perfect,
}

impl Mark {
    /// Every mark, from the worst.
    pub const ALL: [Self; 6] = [
        Self::Terrible,
        Self::Bad,
        Self::Good,
        Self::Awesome,
        Self::Excellent,
        Self::Perfect,
    ];
}
