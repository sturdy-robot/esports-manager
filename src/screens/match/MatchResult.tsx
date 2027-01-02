// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { type ReactLocalization, useLocalization } from "@fluent/react";
import type { AfterMatch, MatchToday, OwnMatch, TeamSummary } from "../../bindings";
import { bracketDay } from "../../components/league/days";
import { LeagueTable } from "../../components/league/LeagueTable";
import { BracketDay, MatchDay } from "../../components/league/MatchDay";
import { matchRoundText, roundText } from "../../components/league/roundText";
import { Button } from "../../components/ui/Button";
import { Card } from "../../components/ui/Card";
import { Crest } from "../../components/ui/Crest";
import { Icon } from "../../components/ui/Icon";
import { useTournament } from "../../hooks/useTournaments";
import { HOME, open } from "../../lib/address";
import { gameDay } from "../../lib/dates";
import { ordinal } from "../../lib/ordinal";
import { MatchFrame, type MatchTheme } from "./MatchFrame";

interface MatchResultProps extends MatchTheme {
  readonly today: MatchToday;
  /** How many games each won, the user's team first. */
  readonly score: readonly [number, number];
  /** The game that decides a tie after this match, if there is one. */
  readonly next: MatchToday | undefined;
}

/** How today's match ended, and what it changed. */
export function MatchResult({ today, score, next, ...theme }: MatchResultProps) {
  const { l10n } = useLocalization();
  const { game } = today;
  const league = game.tournament;
  const isUs = (team: TeamSummary) => team.id === game.us.team.id;
  return (
    <MatchFrame
      {...theme}
      match={game}
      canLeave={false}
      title={score[0] > score[1] ? l10n.getString("match-won") : l10n.getString("match-lost")}
      detail={l10n.getString("match-round-of", {
        round: matchRoundText(l10n, game.round),
        part: league.name,
      })}
      about={({ team, place }) =>
        typeof place === "number" && (
          <p className="text-muted">
            {placeText(l10n, place, isUs(team) && !today.after ? today.place_before : undefined)}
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
          <Card title={l10n.getString("match-changes")}>
            <Changes today={today} next={next} />
          </Card>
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

interface ChangesProps {
  readonly today: MatchToday;
  readonly next: MatchToday | undefined;
}

function Changes({ today: { game, place_before, after }, next }: ChangesProps) {
  const { l10n } = useLocalization();
  const { place, won, lost } = game.us;
  if (after) {
    return <Change {...afterText(l10n, after)} />;
  }
  return (
    <>
      <Change
        title={typeof place === "number" ? placeText(l10n, place, place_before) : undefined}
        help={l10n.getString("match-record", { won, lost })}
      />
      {next && (
        <Change
          title={l10n.getString("match-tie")}
          help={l10n.getString("match-tie-help", { team: next.game.them.team.name })}
        />
      )}
    </>
  );
}

interface ChangeProps {
  readonly title: string | undefined;
  readonly help: string;
}

function Change({ title, help }: ChangeProps) {
  return (
    <div className="flex items-start gap-3">
      <span className="text-muted">
        <Icon name="tournaments" />
      </span>
      <div className="min-w-0 break-words">
        {title && <p className="font-semibold">{title}</p>}
        <p className="text-muted">{help}</p>
      </div>
    </div>
  );
}

/** What a match of a bracket means for the user's team. */
function afterText(l10n: ReactLocalization, after: AfterMatch): ChangeProps {
  switch (after.kind) {
    case "plays_on":
      return {
        title: l10n.getString("match-next", { round: roundText(l10n, after.round) }),
        help: l10n.getString("match-next-help", { day: gameDay(after.day) }),
      };
    case "goes_on":
      return {
        title: l10n.getString("match-goes-on", { stage: after.stage }),
        help: l10n.getString("match-goes-on-help"),
      };
    case "champion":
      return {
        title: l10n.getString("match-champion"),
        help: l10n.getString("match-champion-help"),
      };
    case "out":
      return { title: l10n.getString("match-out"), help: l10n.getString("match-out-help") };
  }
}

/** Every match of the same day. */
function Results({ match: { tournament, day } }: { readonly match: OwnMatch }) {
  const page = useTournament(tournament.id, null);
  if (!page.data) {
    return null;
  }
  const days = page.data.stages.flatMap(({ round_robin }) => round_robin?.days ?? []);
  const today = days.find((one) => one.day === day);
  if (today) {
    return <MatchDay day={today} page={page.data} />;
  }
  const inBracket = bracketDay(page.data, day);
  return inBracket && <BracketDay {...inBracket} page={page.data} />;
}
