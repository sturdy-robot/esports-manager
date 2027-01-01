// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { Localized, type ReactLocalization, useLocalization } from "@fluent/react";
import type { ReactNode } from "react";
import type { Career } from "../bindings";
import { useContinue } from "../hooks/useContinue";
import { useInbox } from "../hooks/useInbox";
import { HOME, INBOX, MATCH, open, SQUAD, TOURNAMENTS, tournamentAddress } from "../lib/address";
import { gameDay } from "../lib/dates";
import { ordinal } from "../lib/ordinal";
import type { Theme } from "../lib/theme";
import { LeaveQuestion } from "./inbox/LeaveQuestion";
import { MoveNotice } from "./MoveNotice";
import { ThemeSwitch } from "./ThemeSwitch";
import { Button } from "./ui/Button";
import type { Place } from "./ui/PlaceLink";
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
  const { groups, fixed, compact } = placesOf(l10n, messages.length);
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

/** `waiting` is how many messages need the user. */
function placesOf(l10n: ReactLocalization, waiting: number) {
  const home: Place = { name: l10n.getString("place-home"), icon: "home", href: HOME };
  const inbox: Place = {
    name: l10n.getString("place-inbox"),
    icon: "inbox",
    href: INBOX,
    waiting,
  };
  const squad: Place = { name: l10n.getString("place-squad"), icon: "squad", href: SQUAD };
  const tournaments: Place = {
    name: l10n.getString("place-tournaments"),
    icon: "tournaments",
    href: TOURNAMENTS,
  };
  const settings: Place = {
    name: l10n.getString("place-settings"),
    icon: "settings",
    href: "#/settings",
  };
  return {
    groups: [
      { places: [home, inbox] },
      { title: l10n.getString("place-group-team"), places: [squad] },
      { title: l10n.getString("place-group-scene"), places: [tournaments] },
    ],
    fixed: [settings],
    compact: [home, inbox, squad, tournaments, settings],
  };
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
      {typeof league?.place === "number" && (
        <Localized
          id="career-place"
          vars={{ place: ordinal(league.place), league: league.tournament.name }}
          elems={{
            league: (
              // biome-ignore lint/a11y/useAnchorContent: the message has the text
              <a
                href={tournamentAddress(league.tournament.id)}
                className="-my-3 inline-flex min-h-11 min-w-11 items-center text-link hover:underline"
              />
            ),
          }}
        >
          <p />
        </Localized>
      )}
    </div>
  );
}
