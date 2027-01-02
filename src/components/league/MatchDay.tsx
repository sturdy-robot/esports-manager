// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import type { MatchDayView, MatchView, TeamSummary, TournamentPage } from "../../bindings";
import { gameDay } from "../../lib/dates";
import { Card } from "../ui/Card";
import { Crest } from "../ui/Crest";
import { MARKED } from "../ui/marked";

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
      <Matches matches={day.matches} page={page} />
    </Card>
  );
}

interface BracketDayProps {
  readonly stage: string;
  readonly day: string;
  readonly matches: readonly MatchView[];
  readonly page: TournamentPage;
}

/** The matches of one day of a play-in or of the playoffs. */
export function BracketDay({ stage, day, matches, page }: BracketDayProps) {
  const { l10n } = useLocalization();
  return (
    <Card title={stage} detail={l10n.getString("match-day-date", { day: gameDay(day) })}>
      <Matches matches={matches} page={page} />
    </Card>
  );
}

function Matches({ matches, page }: Pick<BracketDayProps, "matches" | "page">) {
  return (
    <ul>
      {matches.map((match) => (
        // Two teams can meet again on the same day, but never at the same time.
        <MatchRow key={`${match.hour} ${match.first}`} match={match} page={page} />
      ))}
    </ul>
  );
}

interface MatchRowProps {
  readonly match: MatchView;
  readonly page: TournamentPage;
}

function MatchRow({ match, page }: MatchRowProps) {
  const { l10n } = useLocalization();
  const { first, second, score, is_deciding } = match;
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
      {is_deciding && (
        <span className="col-span-3 pb-1.5 text-center text-label text-muted">
          {l10n.getString("match-deciding")}
        </span>
      )}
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
