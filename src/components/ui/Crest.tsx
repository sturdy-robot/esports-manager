// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

/** A team, always beside its name. An empty square, because packages have no crests yet. */
export function Crest() {
  return (
    <span aria-hidden="true" className="size-10 shrink-0 border border-control bg-meter-track" />
  );
}
