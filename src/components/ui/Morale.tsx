// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { type ReactLocalization, useLocalization } from "@fluent/react";
import { StatusTile } from "./StatusTile";

/** From best to worst. */
export const MORALE_LEVELS = ["very-high", "high", "okay", "low", "very-low"] as const;
type MoraleLevel = (typeof MORALE_LEVELS)[number];

/** The arrow turns from up to down, so it reads without the colour too. */
const LOOKS: Record<MoraleLevel, { readonly tile: string; readonly arrow: string }> = {
  "very-high": { tile: "bg-morale-very-high", arrow: "" },
  high: { tile: "bg-morale-high", arrow: "rotate-45" },
  okay: { tile: "bg-morale-okay", arrow: "rotate-90" },
  low: { tile: "bg-morale-low", arrow: "rotate-135" },
  "very-low": { tile: "bg-morale-very-low", arrow: "rotate-180" },
};

function nameOf(l10n: ReactLocalization, level: MoraleLevel): string {
  switch (level) {
    case "very-high":
      return l10n.getString("morale-very-high");
    case "high":
      return l10n.getString("morale-high");
    case "okay":
      return l10n.getString("morale-okay");
    case "low":
      return l10n.getString("morale-low");
    case "very-low":
      return l10n.getString("morale-very-low");
  }
}

interface MoraleProps {
  readonly level: MoraleLevel;
  readonly showWord?: boolean;
}

/** How a player feels about the team. Only morale and results have colours. */
export function Morale({ level, showWord = false }: MoraleProps) {
  const { l10n } = useLocalization();
  const { tile, arrow } = LOOKS[level];
  return (
    <StatusTile word={nameOf(l10n, level)} showWord={showWord} look={`text-on-morale ${tile}`}>
      <svg
        aria-hidden="true"
        viewBox="0 0 24 24"
        fill="none"
        stroke="currentColor"
        strokeWidth={2.6}
        className={`size-6 ${arrow}`}
      >
        <path d="M12 19 V5.5 M6.5 11 L12 5.5 L17.5 11" />
      </svg>
    </StatusTile>
  );
}
