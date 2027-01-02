// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import type { Career } from "../../bindings";
import { bracketDay, daysToShow, lastTable } from "../../components/league/days";
import { LeagueTable } from "../../components/league/LeagueTable";
import { BracketDay, MatchDay } from "../../components/league/MatchDay";
import { OwnLineUp } from "../../components/OwnLineUp";
import { PageHeader } from "../../components/ui/PageHeader";
import { useTournament } from "../../hooks/useTournaments";
import { gameDay } from "../../lib/dates";
import { NeedsYou } from "./NeedsYou";
import { NextMatch } from "./NextMatch";

/** Where the user's team stands today. */
export function Home({ career }: { readonly career: Career }) {
  const { l10n } = useLocalization();
  const league = career.league?.tournament.id;
  return (
    <>
      <PageHeader
        isSentence
        title={l10n.getString("career-today", { day: gameDay(career.today) })}
      />
      {/* On a phone, the table comes right after the match. */}
      <div className="@container">
        <div className="grid min-w-0 items-start gap-4 @4xl:grid-cols-[minmax(0,1.1fr)_minmax(0,1fr)] @4xl:grid-rows-[auto_auto_1fr]">
          <div className="min-w-0 @4xl:col-start-1 @4xl:row-start-1">
            <NextMatch career={career} />
          </div>
          <div className="flex min-w-0 flex-col gap-4 @4xl:col-start-2 @4xl:row-span-2 @4xl:row-start-1">
            <NeedsYou />
            {league && <LeagueTable id={league} />}
          </div>
          <div className="min-w-0 @4xl:col-start-1 @4xl:row-span-2 @4xl:row-start-2">
            <OwnLineUp />
          </div>
          {league && (
            <div className="min-w-0 @4xl:col-start-2 @4xl:row-start-3">
              <LastMatchDay id={league} />
            </div>
          )}
        </div>
      </div>
    </>
  );
}

/** The newest results. A day without any has nothing to say. */
function LastMatchDay({ id }: { readonly id: string }) {
  const page = useTournament(id, null);
  if (!page.data) {
    return null;
  }
  const inBracket = bracketDay(page.data);
  if (inBracket) {
    return <BracketDay {...inBracket} page={page.data} />;
  }
  const { last } = daysToShow(lastTable(page.data)?.round_robin?.days ?? []);
  return last && <MatchDay day={last} page={page.data} />;
}
