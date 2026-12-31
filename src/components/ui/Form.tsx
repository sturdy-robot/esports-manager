// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { type ReactLocalization, useLocalization } from "@fluent/react";
import { Icon } from "./Icon";
import type { IconName } from "./icons";
import { StatusTile } from "./StatusTile";

/** From best to worst. */
export const FORM_LEVELS = ["hot", "good", "steady", "poor", "cold"] as const;
type FormLevel = (typeof FORM_LEVELS)[number];

/** Fire is good and ice is bad. A filled tile marks the two extremes. */
const FILLED = "bg-meter text-base-surface";
const LOOKS: Record<FormLevel, { readonly icon: IconName; readonly tile: string }> = {
  hot: { icon: "flame", tile: FILLED },
  good: { icon: "flame", tile: "" },
  steady: { icon: "steady", tile: "" },
  poor: { icon: "snowflake", tile: "" },
  cold: { icon: "snowflake", tile: FILLED },
};

function nameOf(l10n: ReactLocalization, level: FormLevel): string {
  switch (level) {
    case "hot":
      return l10n.getString("form-hot");
    case "good":
      return l10n.getString("form-good");
    case "steady":
      return l10n.getString("form-steady");
    case "poor":
      return l10n.getString("form-poor");
    case "cold":
      return l10n.getString("form-cold");
  }
}

interface FormProps {
  readonly level: FormLevel;
  readonly showWord?: boolean;
}

/** How well a player has played lately. */
export function Form({ level, showWord = false }: FormProps) {
  const { l10n } = useLocalization();
  const { icon, tile } = LOOKS[level];
  return (
    <StatusTile word={nameOf(l10n, level)} showWord={showWord} look={tile}>
      <Icon name={icon} />
    </StatusTile>
  );
}
