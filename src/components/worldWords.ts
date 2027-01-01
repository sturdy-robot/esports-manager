// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import type { ReactLocalization } from "@fluent/react";
import type { BackgroundOffer, PackageOffer, RegionOffer } from "../bindings";
import type { IconName } from "./ui/icons";

/*
 * The game translates the names of its own world. Anything else shows the text
 * of its package (docs/specs/packages.md).
 */

export function worldName(
  l10n: ReactLocalization,
  { id, title }: Pick<PackageOffer, "id" | "title">,
): string {
  return id === "package:base" ? l10n.getString("new-world-base") : title;
}

export function regionName(
  l10n: ReactLocalization,
  { id, name }: Pick<RegionOffer, "id" | "name">,
): string {
  return id === "region:brazil" ? l10n.getString("region-brazil") : name;
}

interface BackgroundWords {
  readonly icon: IconName;
  readonly name: string;
  readonly about: string;
}

type Words = (l10n: ReactLocalization) => BackgroundWords;

const BACKGROUNDS: Readonly<Record<string, Words>> = {
  "background:analyst": (l10n) => ({
    icon: "review",
    name: l10n.getString("background-analyst"),
    about: l10n.getString("background-analyst-about"),
  }),
  "background:assistant_coach": (l10n) => ({
    icon: "strategy",
    name: l10n.getString("background-assistant-coach"),
    about: l10n.getString("background-assistant-coach-about"),
  }),
  "background:caster": (l10n) => ({
    icon: "talk",
    name: l10n.getString("background-caster"),
    about: l10n.getString("background-caster-about"),
  }),
  "background:former_pro": (l10n) => ({
    icon: "match",
    name: l10n.getString("background-former-pro"),
    about: l10n.getString("background-former-pro-about"),
  }),
  "background:new_face": (l10n) => ({
    icon: "staff",
    name: l10n.getString("background-new-face"),
    about: l10n.getString("background-new-face-about"),
  }),
  "background:solo_queue_legend": (l10n) => ({
    icon: "solo-queue",
    name: l10n.getString("background-solo-queue-legend"),
    about: l10n.getString("background-solo-queue-legend-about"),
  }),
  "background:streamer": (l10n) => ({
    icon: "stream",
    name: l10n.getString("background-streamer"),
    about: l10n.getString("background-streamer-about"),
  }),
};

export function backgroundWords(
  l10n: ReactLocalization,
  { id, name, about }: BackgroundOffer,
): BackgroundWords {
  return BACKGROUNDS[id]?.(l10n) ?? { icon: "staff", name, about };
}
