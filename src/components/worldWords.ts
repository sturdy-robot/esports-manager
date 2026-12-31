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

export function worldName(l10n: ReactLocalization, { id, title }: PackageOffer): string {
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

export function backgroundWords(
  l10n: ReactLocalization,
  { id, name, about }: BackgroundOffer,
): BackgroundWords {
  switch (id) {
    case "background:former_pro":
      return {
        icon: "match",
        name: l10n.getString("background-former-pro"),
        about: l10n.getString("background-former-pro-about"),
      };
    case "background:analyst":
      return {
        icon: "review",
        name: l10n.getString("background-analyst"),
        about: l10n.getString("background-analyst-about"),
      };
    case "background:new_face":
      return {
        icon: "staff",
        name: l10n.getString("background-new-face"),
        about: l10n.getString("background-new-face-about"),
      };
    default:
      return { icon: "staff", name, about };
  }
}
