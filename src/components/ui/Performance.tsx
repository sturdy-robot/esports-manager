// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { type ReactLocalization, useLocalization } from "@fluent/react";
import { Icon } from "./Icon";
import type { IconName } from "./icons";
import { StatusTile } from "./StatusTile";

/** From worst to best. */
export const PERFORMANCE_MARKS = [
  "terrible",
  "bad",
  "good",
  "awesome",
  "excellent",
  "perfect",
] as const;
type PerformanceMark = (typeof PERFORMANCE_MARKS)[number];

const LOOKS: Record<PerformanceMark, { readonly icon: IconName; readonly tile: string }> = {
  terrible: { icon: "skull", tile: "" },
  bad: { icon: "star-crossed", tile: "" },
  good: { icon: "star", tile: "" },
  awesome: { icon: "star-half", tile: "" },
  excellent: { icon: "star-full", tile: "" },
  perfect: { icon: "crown", tile: "bg-meter text-base-surface" },
};

function nameOf(l10n: ReactLocalization, mark: PerformanceMark): string {
  switch (mark) {
    case "terrible":
      return l10n.getString("performance-terrible");
    case "bad":
      return l10n.getString("performance-bad");
    case "good":
      return l10n.getString("performance-good");
    case "awesome":
      return l10n.getString("performance-awesome");
    case "excellent":
      return l10n.getString("performance-excellent");
    case "perfect":
      return l10n.getString("performance-perfect");
  }
}

interface PerformanceProps {
  readonly mark: PerformanceMark;
  readonly showWord?: boolean;
}

/** How a player did in one match, compared with what their role is expected to do. */
export function Performance({ mark, showWord = false }: PerformanceProps) {
  const { l10n } = useLocalization();
  const { icon, tile } = LOOKS[mark];
  return (
    <StatusTile word={nameOf(l10n, mark)} showWord={showWord} look={tile}>
      <Icon name={icon} />
    </StatusTile>
  );
}
