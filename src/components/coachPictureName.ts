// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import type { ReactLocalization } from "@fluent/react";

type Words = (l10n: ReactLocalization) => string;

/** What each picture shows, for someone who can't see it. */
const NAMES: Readonly<Record<string, Words>> = {
  "picture:coach_1": (l10n) => l10n.getString("picture-coach-1"),
  "picture:coach_2": (l10n) => l10n.getString("picture-coach-2"),
  "picture:coach_3": (l10n) => l10n.getString("picture-coach-3"),
  "picture:coach_4": (l10n) => l10n.getString("picture-coach-4"),
  "picture:coach_5": (l10n) => l10n.getString("picture-coach-5"),
  "picture:coach_6": (l10n) => l10n.getString("picture-coach-6"),
  "picture:coach_7": (l10n) => l10n.getString("picture-coach-7"),
  "picture:coach_8": (l10n) => l10n.getString("picture-coach-8"),
  "picture:coach_9": (l10n) => l10n.getString("picture-coach-9"),
  "picture:coach_10": (l10n) => l10n.getString("picture-coach-10"),
  "picture:coach_11": (l10n) => l10n.getString("picture-coach-11"),
  "picture:coach_12": (l10n) => l10n.getString("picture-coach-12"),
  "picture:coach_13": (l10n) => l10n.getString("picture-coach-13"),
  "picture:coach_14": (l10n) => l10n.getString("picture-coach-14"),
  "picture:coach_15": (l10n) => l10n.getString("picture-coach-15"),
  "picture:coach_16": (l10n) => l10n.getString("picture-coach-16"),
  "picture:coach_17": (l10n) => l10n.getString("picture-coach-17"),
  "picture:coach_18": (l10n) => l10n.getString("picture-coach-18"),
  "picture:coach_19": (l10n) => l10n.getString("picture-coach-19"),
  "picture:coach_20": (l10n) => l10n.getString("picture-coach-20"),
};

export function coachPictureName(l10n: ReactLocalization, id: string): string {
  const words = NAMES[id];
  if (words) {
    return words(l10n);
  }
  return l10n.getString("picture-silhouette", { number: id.replace(/\D/g, "") });
}
