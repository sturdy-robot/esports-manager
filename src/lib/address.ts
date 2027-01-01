// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

/** The first page of a career. */
export const HOME = "#/home";
/** What waits for the user's answer. */
export const INBOX = "#/inbox";
export const SQUAD = "#/squad";
/** Today's match, before and after it. */
export const MATCH = "#/match";
export const TOURNAMENTS = "#/tournaments";

/** Opens a page, or the main menu without an address. */
export function open(address: string): void {
  window.location.hash = address;
}

/** The page of one tournament, such as `#/tournaments/tournament:cbloko`. */
export function tournamentAddress(id: string): string {
  return `${TOURNAMENTS}/${id}`;
}

/** The id of the tournament that an address names, if it names one. */
export function tournamentIn(address: string): string | undefined {
  const start = `${TOURNAMENTS}/`;
  return address.startsWith(start) ? address.slice(start.length) : undefined;
}

/** The page of one message, such as `#/inbox/3`. */
export function messageAddress(number: number): string {
  return `${INBOX}/${number}`;
}

/** The number of the message that an address names, if it names one. */
export function messageIn(address: string): number | undefined {
  const start = `${INBOX}/`;
  const number = address.startsWith(start) ? Number(address.slice(start.length)) : Number.NaN;
  return Number.isInteger(number) && number > 0 ? number : undefined;
}

/** Whether a page is the place, or is opened from it. */
export function isIn(place: string, address: string): boolean {
  return address === place || address.startsWith(`${place}/`);
}
