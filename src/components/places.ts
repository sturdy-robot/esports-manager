// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import type { ReactLocalization } from "@fluent/react";
import { HOME, INBOX, MORE, NEWS, SQUAD, TOURNAMENTS } from "../lib/address";
import type { Place } from "./ui/PlaceLink";

/**
 * Where the bars of a career lead. `waiting` is how many messages need the user,
 * and `players` has the pages of their own players, which belong to the squad.
 */
export function placesOf(
  l10n: ReactLocalization,
  waiting: number,
  players: readonly string[] = [],
) {
  const home: Place = { name: l10n.getString("place-home"), icon: "home", href: HOME };
  const inbox: Place = {
    name: l10n.getString("place-inbox"),
    icon: "inbox",
    href: INBOX,
    waiting,
  };
  const news: Place = { name: l10n.getString("place-news"), icon: "news", href: NEWS };
  const squad: Place = {
    name: l10n.getString("place-squad"),
    icon: "squad",
    href: SQUAD,
    holds: players,
  };
  const tournaments: Place = {
    name: l10n.getString("place-tournaments"),
    icon: "tournaments",
    href: TOURNAMENTS,
  };
  const settings: Place = {
    name: l10n.getString("place-settings"),
    icon: "settings",
    href: "#/settings",
  };
  // What the bottom bar has no room for.
  const others = [[news], [settings]];
  const more: Place = {
    name: l10n.getString("place-more"),
    icon: "menu",
    href: MORE,
    holds: others.flat().map(({ href }) => href),
  };
  return {
    groups: [
      { places: [home, inbox, news] },
      { title: l10n.getString("place-group-team"), places: [squad] },
      { title: l10n.getString("place-group-scene"), places: [tournaments] },
    ],
    fixed: [settings],
    compact: [home, inbox, squad, tournaments, more],
    others,
  };
}
