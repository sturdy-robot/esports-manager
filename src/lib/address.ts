// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

export const TOURNAMENTS = "#/tournaments";

/** The page of one tournament, such as `#/tournaments/tournament:cbloko`. */
export function tournamentAddress(id: string): string {
  return `${TOURNAMENTS}/${id}`;
}

/** The id of the tournament that an address names, if it names one. */
export function tournamentIn(address: string): string | undefined {
  const start = `${TOURNAMENTS}/`;
  return address.startsWith(start) ? address.slice(start.length) : undefined;
}

/** Whether a page is the place, or is opened from it. */
export function isIn(place: string, address: string): boolean {
  return address === place || address.startsWith(`${place}/`);
}
