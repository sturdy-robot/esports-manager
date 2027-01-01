// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import type { MatchDayView, MatchView, TeamSummary, TournamentPage } from "../../bindings";
import { Card } from "../../components/ui/Card";
import { Crest } from "../../components/ui/Crest";
import { MARKED } from "../../components/ui/marked";
import { gameDay } from "../../lib/dates";

interface MatchDayProps {
  readonly day: MatchDayView;
  readonly page: TournamentPage;
  /** Says how long each match is, in place of the date. */
  readonly bestOf?: number;
}

/** The matches of one day, with their scores or their times. */
export function MatchDay({ day, page, bestOf }: MatchDayProps) {
  const { l10n } = useLocalization();
  const number = { number: day.number };
  const isToday = day.day === page.today;
  const date = l10n.getString("match-day-date", { day: gameDay(day.day) });
  const length = bestOf === undefined ? "" : l10n.getString("match-best-of", { games: bestOf });
  return (
    <Card
      title={
        isToday ? l10n.getString("match-day-today", number) : l10n.getString("match-day", number)
      }
      detail={isToday && length ? length : date}
    >
      <ul>
        {day.matches.map((match) => (
          <MatchRow key={`${match.first} ${match.second}`} match={match} page={page} />
        ))}
      </ul>
    </Card>
  );
}

interface MatchRowProps {
  readonly match: MatchView;
  readonly page: TournamentPage;
}

function MatchRow({ match, page }: MatchRowProps) {
  const { l10n } = useLocalization();
  const { first, second, score } = match;
  const isYours = first === page.yours || second === page.yours;
  return (
    <li
      className={`grid min-h-11 grid-cols-[minmax(0,1fr)_minmax(3.5rem,max-content)_minmax(0,1fr)] items-center border-divider border-s-3 border-t px-2 py-0.5 ${isYours ? MARKED : "border-s-transparent"}`}
    >
      <Team team={page.teams[first]} isWinner={Boolean(score && score[0] > score[1])} isFirst />
      {score ? (
        <span className="text-center font-semibold">
          {l10n.getString("match-score", { first: score[0], second: score[1] })}
        </span>
      ) : (
        <span className="text-center text-muted">
          {l10n.getString("match-time", { hour: match.hour })}
        </span>
      )}
      <Team team={page.teams[second]} isWinner={Boolean(score && score[1] > score[0])} />
    </li>
  );
}

interface TeamProps {
  readonly team: TeamSummary | undefined;
  readonly isWinner: boolean;
  /** The logos of both teams are beside the score. */
  readonly isFirst?: boolean;
}

function Team({ team, isWinner, isFirst = false }: TeamProps) {
  return (
    <span
      className={`flex min-w-0 items-center gap-2 ${isFirst ? "justify-end text-end" : "flex-row-reverse justify-end"} ${isWinner ? "font-semibold" : ""}`}
    >
      <span className="min-w-0 break-words">{team?.name}</span>
      <Crest logo={team?.logo} size="tiny" />
    </span>
  );
}
