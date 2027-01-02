// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { Localized, useLocalization } from "@fluent/react";
import type { ReactNode } from "react";
import type { Career, OwnLeague } from "../bindings";
import { useContinue } from "../hooks/useContinue";
import { useInbox } from "../hooks/useInbox";
import { useSquad } from "../hooks/useSquad";
import { HOME, MATCH, open, playerAddress, tournamentAddress } from "../lib/address";
import { gameDay } from "../lib/dates";
import { ordinal } from "../lib/ordinal";
import type { Theme } from "../lib/theme";
import { LeaveQuestion } from "./inbox/LeaveQuestion";
import { MoveNotice } from "./MoveNotice";
import { placesOf } from "./places";
import { ThemeSwitch } from "./ThemeSwitch";
import { Button } from "./ui/Button";
import { Shell } from "./ui/Shell";

interface CareerShellProps {
  readonly career: Career;
  readonly address: string;
  readonly theme: Theme;
  readonly onThemeSwitch: () => void;
  readonly children: ReactNode;
}

/** The bars of a career. A place is here once it has a page. */
export function CareerShell({ career, address, theme, onThemeSwitch, children }: CareerShellProps) {
  const { l10n } = useLocalization();
  const messages = useInbox().data?.open ?? [];
  const next = useContinue(career.today, address, messages);
  const { goOn } = next;
  const { starters = [], substitutes = [] } = useSquad().data ?? {};
  const players = [...starters, ...substitutes].map(({ id }) => playerAddress(id));
  const { groups, fixed, compact } = placesOf(l10n, messages.length, players);
  return (
    <Shell
      groups={groups}
      fixed={fixed}
      compact={compact}
      current={address}
      team={career.team}
      detail={<Now career={career} isOnHome={address === HOME} waiting={messages.length} />}
      tools={<ThemeSwitch theme={theme} onSwitch={onThemeSwitch} />}
      action={
        career.has_match_today ? (
          <Button
            kind="main"
            icon="resume"
            label={l10n.getString("career-play-match")}
            onPress={() => open(MATCH)}
          />
        ) : (
          <Button
            kind="main"
            icon="continue"
            label={l10n.getString("career-continue")}
            state={
              goOn.isPending
                ? { status: "busy", label: l10n.getString("career-moving") }
                : { status: "ready" }
            }
            onPress={next.press}
          />
        )
      }
    >
      {goOn.error && (
        <MoveNotice
          title={l10n.getString("career-not-moved")}
          problem={goOn.error}
          onRetry={() => goOn.mutate(goOn.variables ?? [])}
        />
      )}
      {next.isAsking && (
        <LeaveQuestion
          messages={next.due}
          onLeave={next.leave}
          onAnswer={next.show}
          onClose={next.stop}
        />
      )}
      {children}
    </Shell>
  );
}

interface NowProps {
  readonly career: Career;
  /** There, the day is the title. */
  readonly isOnHome: boolean;
  /** How many messages wait for an answer. */
  readonly waiting: number;
}

/** The day, and how the league goes. Both change when time moves. */
function Now({ career: { today, league }, isOnHome, waiting }: NowProps) {
  const { l10n } = useLocalization();
  return (
    <div className="flex flex-wrap gap-x-4">
      {/* Without the page changing, a screen reader has no other sign of it. */}
      <p aria-live="polite" className={isOnHome ? "sr-only" : "first-letter:uppercase"}>
        {l10n.getString("career-today", { day: gameDay(today) })}
      </p>
      {/* The number in the sidebar says it to everybody else. */}
      <p aria-live="polite" className="sr-only">
        {waiting > 0 && l10n.getString("inbox-waiting", { count: waiting })}
      </p>
      {league && <League league={league} />}
    </div>
  );
}

/** The stage in which the team still plays, or else its place in the table. */
function League({ league: { tournament, place, bracket } }: { readonly league: OwnLeague }) {
  const common = {
    elems: {
      league: (
        // biome-ignore lint/a11y/useAnchorContent: the message has the text
        <a
          href={tournamentAddress(tournament.id)}
          className="-my-3 inline-flex min-h-11 min-w-11 items-center text-link hover:underline"
        />
      ),
    },
    children: <p />,
  };
  const league = tournament.name;
  if (bracket) {
    return <Localized id="career-stage" vars={{ stage: bracket, league }} {...common} />;
  }
  return (
    typeof place === "number" && (
      <Localized id="career-place" vars={{ place: ordinal(place), league }} {...common} />
    )
  );
}
