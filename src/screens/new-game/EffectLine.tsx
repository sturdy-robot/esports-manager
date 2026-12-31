// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { type ReactLocalization, useLocalization } from "@fluent/react";
import type { Effect, EffectOffer } from "../../bindings";
import { Icon } from "../../components/ui/Icon";

/** What a background changes in the game, unlike the story above it. */
export function EffectLine({ effect, is_plus, is_built }: EffectOffer) {
  const { l10n } = useLocalization();
  return (
    <span className="mt-1 flex items-start gap-2">
      <span className={`flex h-lh shrink-0 items-center ${is_plus ? "text-link" : "text-warning"}`}>
        <Icon name={is_plus ? "add" : "remove-one"} />
      </span>
      <span className="flex min-w-0 grow flex-wrap justify-between gap-x-4">
        <span className="min-w-0 break-words">{effectText(l10n, effect)}</span>
        {!is_built && <span className="text-label text-muted">{l10n.getString("menu-soon")}</span>}
      </span>
    </span>
  );
}

function effectText(l10n: ReactLocalization, effect: Effect): string {
  switch (effect) {
    case "close_rival_ranges":
      return l10n.getString("effect-close-rival-ranges");
    case "close_solo_queue_ranges":
      return l10n.getString("effect-close-solo-queue-ranges");
    case "more_trust":
      return l10n.getString("effect-more-trust");
    case "better_first_talks":
      return l10n.getString("effect-better-first-talks");
    case "better_team_talks":
      return l10n.getString("effect-better-team-talks");
    case "patient_board":
      return l10n.getString("effect-patient-board");
    case "gain_fans":
      return l10n.getString("effect-gain-fans");
    case "less_trust":
      return l10n.getString("effect-less-trust");
    case "less_trust_from_veterans":
      return l10n.getString("effect-less-trust-from-veterans");
    case "fewer_offers":
      return l10n.getString("effect-fewer-offers");
    case "harsher_news":
      return l10n.getString("effect-harsher-news");
    case "impatient_board":
      return l10n.getString("effect-impatient-board");
    case "lose_fans":
      return l10n.getString("effect-lose-fans");
  }
}
