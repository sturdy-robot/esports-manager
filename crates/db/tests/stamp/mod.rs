// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What the system gives a career, the same in every test.

use std::io;

use db::Stamp;

#[expect(clippy::unnecessary_wraps, reason = "asking the system can fail")]
pub(crate) const fn stamp() -> io::Result<Stamp> {
    Ok(Stamp {
        career: 1,
        seed: 7,
        made: 100,
    })
}
