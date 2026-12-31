// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import type { ReactLocalization } from "@fluent/react";
import type { RoleSummary } from "../bindings";
import type { IconName } from "./ui/icons";

/**
 * The game's own icon and word for the five roles it knows. Any other role
 * shows the name from its package (docs/specs/packages.md).
 */
export function mobaRole(
  l10n: ReactLocalization,
  { id, name }: RoleSummary,
): { readonly icon: IconName; readonly word: string } {
  switch (id) {
    case "role:top":
      return { icon: "top", word: l10n.getString("role-top") };
    case "role:jungle":
      return { icon: "jungle", word: l10n.getString("role-jungle") };
    case "role:mid":
      return { icon: "mid", word: l10n.getString("role-mid") };
    case "role:bot":
      return { icon: "bot", word: l10n.getString("role-bot") };
    case "role:support":
      return { icon: "support", word: l10n.getString("role-support") };
    default:
      return { icon: "role", word: name };
  }
}
