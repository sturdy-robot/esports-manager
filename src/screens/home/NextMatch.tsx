// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { type ReactLocalization, useLocalization } from "@fluent/react";
import type { Career, MatchSide, OwnMatch } from "../../bindings";
import { matchRoundText } from "../../components/league/roundText";
import { TeamForm } from "../../components/TeamForm";
import { Card } from "../../components/ui/Card";
import { Crest } from "../../components/ui/Crest";
import { EmptyState, ErrorState, LoadingState } from "../../components/ui/States";
import { useNextMatch } from "../../hooks/useMatches";
import { gameDay } from "../../lib/dates";

/** When the next match is, and how the other team is doing. */
export function NextMatch({ career }: { readonly career: Career }) {
  const { l10n } = useLocalization();
  const next = useNextMatch();
  const title = l10n.getString("next-match");
  if (next.data) {
    return (
      <Card title={title} detail={matchRoundText(l10n, next.data.round)}>
        <Teams match={next.data} today={career.today} />
      </Card>
    );
  }
  return (
    <Card title={title}>
      {next.isPending && <LoadingState rows={1} />}
      {next.isError && (
        <ErrorState
          title={l10n.getString("matches-failed")}
          help={l10n.getString("matches-failed-help")}
          onRetry={() => next.refetch()}
        />
      )}
      {next.isSuccess && (
        <EmptyState
          title={l10n.getString("next-match-none")}
          help={l10n.getString("next-match-none-help")}
        />
      )}
    </Card>
  );
}

/**
 * With little space, only the other team fits. The user knows their own. With
 * more, each team has room for its logo beside five results.
 */
function Teams({ match, today }: { readonly match: OwnMatch; readonly today: string }) {
  const { l10n } = useLocalization();
  return (
    <div className="@container">
      <div className="flex flex-wrap items-center justify-between gap-x-4 gap-y-3 py-1 @min-[30rem]:flex-nowrap">
        <div className="hidden flex-1 @min-[30rem]:block @min-[30rem]:min-w-44 @min-[30rem]:basis-0">
          <Side side={match.us} />
        </div>
        <div className="min-w-0 flex-1 basis-36 @min-[30rem]:order-last @min-[30rem]:min-w-44 @min-[30rem]:basis-0 @min-[30rem]:flex @min-[30rem]:justify-end">
          <Side side={match.them} isAtEnd />
        </div>
        <div className="ms-auto text-end @min-[30rem]:mx-0 @min-[30rem]:text-center">
          <p className="font-semibold">{timeText(l10n, match, today)}</p>
          <p className="text-muted">{l10n.getString("match-best-of", { games: match.best_of })}</p>
        </div>
      </div>
    </div>
  );
}

function timeText(l10n: ReactLocalization, { day, hour }: OwnMatch, today: string): string {
  return day === today
    ? l10n.getString("match-today-at", { hour })
    : l10n.getString("match-at", { day: gameDay(day), hour });
}

interface SideProps {
  readonly side: MatchSide;
  /** The logos are at both ends of a wide card. */
  readonly isAtEnd?: boolean;
}

function Side({ side, isAtEnd = false }: SideProps) {
  return (
    <div
      className={`flex min-w-0 items-center gap-3 ${isAtEnd ? "@min-[30rem]:flex-row-reverse @min-[30rem]:text-end" : ""}`}
    >
      <Crest logo={side.team.logo} size="match" />
      <div
        className={`flex min-w-0 flex-col gap-1 ${isAtEnd ? "@min-[30rem]:items-end @min-[30rem]:*:justify-end" : ""}`}
      >
        <p className="break-words font-semibold text-name">{side.team.name}</p>
        <TeamForm side={side} />
      </div>
    </div>
  );
}
