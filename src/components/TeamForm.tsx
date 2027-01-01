// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import type { MatchSide } from "../bindings";
import { ordinal } from "../lib/ordinal";
import { LastFive } from "./ui/Result";

/** How a team is doing: its place and its last matches. Before the first one, nothing. */
export function TeamForm({ side: { place, last } }: { readonly side: MatchSide }) {
  const { l10n } = useLocalization();
  return (
    <div className="flex flex-wrap items-center gap-x-3 gap-y-1">
      {typeof place === "number" && (
        <p className="text-muted">{l10n.getString("place-ordinal", { place: ordinal(place) })}</p>
      )}
      {last.length > 0 && <LastFive canWrap results={last.map((won) => (won ? "won" : "lost"))} />}
    </div>
  );
}
