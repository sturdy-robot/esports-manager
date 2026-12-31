// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

/** Picks one of a few looks for an id. The same id always gets the same one. */
export function pickFor<Look>(id: string, looks: readonly [Look, ...Look[]]): Look {
  const total = [...id].reduce(
    (sum, letter) => (sum * 31 + (letter.codePointAt(0) ?? 0)) % 9973,
    7,
  );
  return looks[total % looks.length] ?? looks[0];
}
