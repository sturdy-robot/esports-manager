// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import { useState } from "react";
import type { BracketMatchView, PartName, TournamentPage } from "../../bindings";
import { SegmentedChoice } from "../ui/SegmentedChoice";
import { MatchName, MatchTeams } from "./BracketMatch";

interface BracketListProps {
  readonly matches: readonly BracketMatchView[];
  readonly page: TournamentPage;
}

const hasPart = (matches: readonly BracketMatchView[], part: PartName) =>
  matches.some((match) => match.part === part);

/** Every match by round, one part after the other. */
export function BracketList({ matches, page }: BracketListProps) {
  const { l10n } = useLocalization();
  const parts = (["upper", "lower", "final"] as const).filter((part) => hasPart(matches, part));
  return parts.map((part) => (
    <section key={part} aria-label={l10n.getString("bracket-part", { part })}>
      <Matches shown={[part]} matches={matches} page={page} />
    </section>
  ));
}

/** One part at a time, for a small window. Both parts lead to the last match. */
export function BracketParts({ matches, page }: BracketListProps) {
  const { l10n } = useLocalization();
  const [part, setPart] = useState<PartName>(() => partOf(matches, page.yours));
  if (!hasPart(matches, "lower")) {
    return <Matches shown={["upper"]} matches={matches} page={page} />;
  }
  return (
    <div className="flex flex-col gap-4">
      <SegmentedChoice
        words={{ "aria-label": l10n.getString("bracket-parts") }}
        value={part}
        onChange={setPart}
        options={(["upper", "lower"] as const).map((value) => ({
          value,
          label: l10n.getString("bracket-part", { part: value }),
        }))}
      />
      <Matches shown={[part, "final"]} matches={matches} page={page} />
    </div>
  );
}

/** The part with the last match of this team. */
function partOf(matches: readonly BracketMatchView[], team: string): PartName {
  const last = matches.findLast(({ first, second }) => [first.team, second.team].includes(team));
  return last?.part === "lower" ? "lower" : "upper";
}

interface MatchesProps extends BracketListProps {
  readonly shown: readonly PartName[];
}

function Matches({ shown, matches, page }: MatchesProps) {
  const entries = [...matches.entries()].filter(([, { part }]) => shown.includes(part));
  return (
    <ol className="grid grid-cols-[repeat(auto-fit,minmax(min(100%,17rem),1fr))] gap-4">
      {entries.map(([index, match]) => (
        <li key={index} className="flex min-w-0 flex-col gap-0.5">
          <MatchName match={match} page={page} matches={matches} />
          <MatchTeams match={match} page={page} matches={matches} />
        </li>
      ))}
    </ol>
  );
}
