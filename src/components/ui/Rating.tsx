// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import type { Rating as RatingData } from "../../bindings";
import { Meter } from "./Meter";

interface RatingProps {
  readonly rating: RatingData;
}

const endsOf = ({ exact, range }: RatingData) =>
  exact === undefined ? range : { least: exact, most: exact };

/** How good a player is at something. Bold is exact, and the rest is a range. */
export function Rating({ rating }: RatingProps) {
  const { l10n } = useLocalization();
  const { least, most } = endsOf(rating);
  return rating.exact === undefined ? (
    <span>{l10n.getString("ovr-range", { least, most })}</span>
  ) : (
    <span className="font-semibold">{rating.exact}</span>
  );
}

/** A bar for the same number, which makes several of them easy to compare. */
export function RatingMeter({ rating }: RatingProps) {
  return <Meter {...endsOf(rating)} />;
}
