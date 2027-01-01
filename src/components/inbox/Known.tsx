// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import type { MessagePlayer } from "../../bindings";
import { listOf, sentence } from "../../lib/list";

interface KnownProps {
  readonly player: MessagePlayer;
  readonly hasTrust?: boolean;
}

/** What the user knows about a player, which grows with every talk. */
export function Known({ player, hasTrust = true }: KnownProps) {
  const { l10n } = useLocalization();
  const language = document.documentElement.lang;
  const known = player.known.map((description) =>
    l10n.getString("player-description", { description }),
  );
  const words = sentence(listOf(known, language), language);
  return (
    <p className="text-muted">
      {words
        ? l10n.getString("message-known", { words })
        : l10n.getString("message-unknown", { player: player.nickname })}{" "}
      {hasTrust && l10n.getString("message-trust", { trust: player.trust })}
    </p>
  );
}
