// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

/** The first page of a career. */
export const HOME = "#/home";
/** What waits for the user's answer. */
export const INBOX = "#/inbox";
/** What the portals write. */
export const NEWS = "#/news";
export const SQUAD = "#/squad";
const PLAYERS = "#/players";
/** Today's match, before and after it. */
export const MATCH = "#/match";
/** In a small window, the places that its bar has no room for. */
export const MORE = "#/more";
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
  return idIn(TOURNAMENTS, address);
}

/** The page of one player, such as `#/players/player:pavio`. */
export function playerAddress(id: string): string {
  return `${PLAYERS}/${id}`;
}

/** The id of the player that an address names, if it names one. */
export function playerIn(address: string): string | undefined {
  return idIn(PLAYERS, address);
}

/** The page of one message, such as `#/inbox/3`. */
export function messageAddress(number: number): string {
  return `${INBOX}/${number}`;
}

/** The number of the message that an address names, if it names one. */
export function messageIn(address: string): number | undefined {
  return numberIn(INBOX, address);
}

/** The page of one article, such as `#/news/12`. */
export function articleAddress(number: number): string {
  return `${NEWS}/${number}`;
}

/** The number of the article that an address names, if it names one. */
export function articleIn(address: string): number | undefined {
  return numberIn(NEWS, address);
}

function idIn(place: string, address: string): string | undefined {
  const start = `${place}/`;
  return address.startsWith(start) ? address.slice(start.length) : undefined;
}

function numberIn(place: string, address: string): number | undefined {
  const number = Number(idIn(place, address) ?? Number.NaN);
  return Number.isInteger(number) && number > 0 ? number : undefined;
}

/** Whether a page is the place, or is opened from it. */
export function isIn(place: string, address: string): boolean {
  return address === place || address.startsWith(`${place}/`);
}
