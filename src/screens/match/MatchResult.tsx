// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { type ReactLocalization, useLocalization } from "@fluent/react";
import type { MatchToday, OwnMatch } from "../../bindings";
import { LeagueTable } from "../../components/league/LeagueTable";
import { MatchDay } from "../../components/league/MatchDay";
import { Button } from "../../components/ui/Button";
import { Card } from "../../components/ui/Card";
import { Crest } from "../../components/ui/Crest";
import { Icon } from "../../components/ui/Icon";
import { useTournament } from "../../hooks/useTournaments";
import { HOME, open } from "../../lib/address";
import { ordinal } from "../../lib/ordinal";
import { MatchFrame, type MatchTheme } from "./MatchFrame";

interface MatchResultProps extends MatchTheme {
  readonly today: MatchToday;
  /** How many games each won, the user's team first. */
  readonly score: readonly [number, number];
}

/** How today's match ended, and what it changed. */
export function MatchResult({ today, score, ...theme }: MatchResultProps) {
  const { l10n } = useLocalization();
  const { game } = today;
  const league = game.tournament;
  return (
    <MatchFrame
      {...theme}
      match={game}
      canLeave={false}
      title={score[0] > score[1] ? l10n.getString("match-won") : l10n.getString("match-lost")}
      detail={l10n.getString("match-day-of", { number: game.match_day, league: league.name })}
      about={({ team, place }) =>
        typeof place === "number" && (
          <p className="text-muted">
            {placeText(l10n, place, team.id === game.us.team.id ? today.place_before : undefined)}
          </p>
        )
      }
      footer={
        <Button
          kind="main"
          icon="home"
          label={l10n.getString("match-to-home")}
          onPress={() => open(HOME)}
        />
      }
    >
      <Score match={game} score={score} />
      <div className="grid min-w-0 items-start gap-4 @4xl:grid-cols-2">
        <div className="flex min-w-0 flex-col gap-4 @4xl:order-last">
          <Changes today={today} />
          <Results match={game} />
        </div>
        <LeagueTable id={league.id} />
      </div>
    </MatchFrame>
  );
}

interface ScoreProps {
  readonly match: OwnMatch;
  readonly score: readonly [number, number];
}

function Score({ match: { us, them, best_of }, score: [ours, theirs] }: ScoreProps) {
  const { l10n } = useLocalization();
  return (
    <section className="bg-raised px-5 py-4">
      <p className="sr-only">
        {l10n.getString("match-final", {
          us: us.team.name,
          ours,
          them: them.team.name,
          theirs,
        })}
      </p>
      <div aria-hidden="true" className="flex items-center gap-4">
        <div className="flex min-w-0 flex-1 items-center gap-4">
          <Crest logo={us.team.logo} size="large" />
          <span className="min-w-0 break-words font-semibold text-name max-md:hidden">
            {us.team.name}
          </span>
        </div>
        <div className="text-center">
          <p className="whitespace-nowrap font-semibold text-score">
            {l10n.getString("match-score", { first: ours, second: theirs })}
          </p>
          <p className="text-muted">{l10n.getString("match-best-of", { games: best_of })}</p>
        </div>
        <div className="flex min-w-0 flex-1 items-center justify-end gap-4 text-end">
          <span className="min-w-0 break-words font-semibold text-name max-md:hidden">
            {them.team.name}
          </span>
          <Crest logo={them.team.logo} size="large" />
        </div>
      </div>
    </section>
  );
}

function placeText(l10n: ReactLocalization, now: number, before: number | null | undefined) {
  const text = (place: number) => l10n.getString("place-ordinal", { place: ordinal(place) });
  if (typeof before !== "number") {
    return text(now);
  }
  if (now === before) {
    return l10n.getString("match-place-same", { now: text(now) });
  }
  const places = { now: text(now), before: text(before) };
  return now < before
    ? l10n.getString("match-place-up", places)
    : l10n.getString("match-place-down", places);
}

function Changes({ today: { game, place_before } }: { readonly today: MatchToday }) {
  const { l10n } = useLocalization();
  const { place, won, lost } = game.us;
  return (
    <Card title={l10n.getString("match-changes")}>
      <div className="flex items-start gap-3">
        <span className="text-muted">
          <Icon name="tournaments" />
        </span>
        <div className="min-w-0 break-words">
          {typeof place === "number" && (
            <p className="font-semibold">{placeText(l10n, place, place_before)}</p>
          )}
          <p className="text-muted">{l10n.getString("match-record", { won, lost })}</p>
        </div>
      </div>
    </Card>
  );
}

/** Every match of the same day. */
function Results({ match: { tournament, day } }: { readonly match: OwnMatch }) {
  const page = useTournament(tournament.id, null);
  const days = page.data?.stages.flatMap(({ round_robin }) => round_robin?.days ?? []);
  const today = days?.find((one) => one.day === day);
  return page.data && today && <MatchDay day={today} page={page.data} />;
}
