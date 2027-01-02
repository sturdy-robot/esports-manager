// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import { useEffect, useState } from "react";
import { ErrorState } from "../../components/ui/States";
import { useMatchesToday } from "../../hooks/useMatches";
import { HOME } from "../../lib/address";
import { focusTitle } from "../../lib/focus";
import { BeforeMatch } from "./BeforeMatch";
import type { MatchTheme } from "./MatchFrame";
import { MatchResult } from "./MatchResult";

/** Today's match, before or after it. Without one, the user goes to Home. A
 * result stays until they leave, although another game can follow it. */
export function Match(theme: MatchTheme) {
  const { l10n } = useLocalization();
  const today = useMatchesToday();
  const [isWatching, setIsWatching] = useState(false);
  const hasNone = today.isSuccess && today.data.length === 0;
  const last = today.data?.findLast(({ game }) => game.score);
  const next = today.data?.find(({ game }) => !game.score);
  const shown = isWatching ? (last ?? next) : (next ?? last);
  const score = shown?.game.score;
  useEffect(() => {
    if (hasNone) {
      // The address of a match that isn't there stays out of the history.
      window.location.replace(HOME);
    }
  }, [hasNone]);
  const isOver = Boolean(score);
  // The title changes when the match opens and when it ends.
  // biome-ignore lint/correctness/useExhaustiveDependencies: each new title needs it
  useEffect(focusTitle, [isOver, today.isPending]);

  if (today.isError) {
    return (
      <main className="mx-auto flex max-w-3xl flex-col gap-4 p-6">
        <h1 tabIndex={-1} className="font-semibold text-page">
          {l10n.getString("match-title")}
        </h1>
        <ErrorState
          title={l10n.getString("matches-failed")}
          help={l10n.getString("matches-failed-help")}
          onRetry={() => today.refetch()}
        />
      </main>
    );
  }
  // Rust answers at once, so waiting shows nothing.
  if (!shown) {
    return null;
  }
  return score ? (
    <MatchResult {...theme} today={shown} score={score} next={next} />
  ) : (
    <BeforeMatch {...theme} today={shown} onPlay={() => setIsWatching(true)} />
  );
}
