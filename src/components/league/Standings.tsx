// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { type ReactLocalization, useLocalization } from "@fluent/react";
import { useId } from "react";
import type { LeadsTo, TableGroup, TableLine, TournamentPage } from "../../bindings";
import { CardHead } from "../ui/Card";
import { Crest } from "../ui/Crest";
import { Icon } from "../ui/Icon";
import type { IconName } from "../ui/icons";
import { MARKED } from "../ui/marked";
import { LastFive } from "../ui/Result";

interface StandingsProps {
  /** The name of the stage. */
  readonly name: string;
  readonly groups: readonly TableGroup[];
  readonly page: TournamentPage;
  /** Outside the page of its tournament, the table says what it is. */
  readonly head?: { readonly title: string; readonly link: { label: string; href: string } };
}

const PLACE = "w-9 ps-2 text-muted md:ps-3";
const NUMBER = "w-12 pe-2 text-end md:w-16 md:pe-4";
/** In the narrowest windows, only the numbers fit beside the names. */
const LAST = "hidden w-33 @sm:table-cell md:w-38";

/** A league's table. Its groups say where the places lead (COMP-005). */
export function Standings({ name, groups, page, head }: StandingsProps) {
  const { l10n } = useLocalization();
  const id = useId();
  return (
    <div className="@container min-w-0 bg-raised md:px-5 md:py-4">
      {head && (
        <div className="px-3 pt-4 pb-2 md:px-0 md:pt-0">
          <CardHead id={id} {...head} />
        </div>
      )}
      <table aria-label={name} className="w-full table-fixed border-collapse">
        <thead className="text-label text-muted">
          <tr className="border-divider border-b">
            <th scope="col" className={`h-8 text-start font-normal ${PLACE}`}>
              <span aria-hidden="true">{l10n.getString("standings-place-short")}</span>
              <span className="sr-only">{l10n.getString("standings-place")}</span>
            </th>
            <th scope="col" className="text-start font-normal">
              {l10n.getString("standings-team")}
            </th>
            <th scope="col" className={`font-normal ${NUMBER}`}>
              {l10n.getString("standings-won")}
            </th>
            <th scope="col" className={`font-normal ${NUMBER}`}>
              {l10n.getString("standings-lost")}
            </th>
            <th scope="col" className={`text-start font-normal ${LAST}`}>
              {l10n.getString("standings-last")}
            </th>
          </tr>
        </thead>
        {groups.map((group) => (
          <tbody key={group.lines[0]?.place}>
            <GroupTitle leadsTo={group.leads_to ?? null} />
            {group.lines.map((line) => (
              <Line key={line.team} line={line} page={page} />
            ))}
          </tbody>
        ))}
      </table>
    </div>
  );
}

interface GroupText {
  readonly icon: IconName;
  readonly name: string;
  readonly note: string | undefined;
}

function textOf(l10n: ReactLocalization, leadsTo: LeadsTo | null): GroupText {
  if (!leadsTo) {
    return {
      icon: "close",
      name: l10n.getString("standings-out"),
      note: l10n.getString("standings-out-note"),
    };
  }
  const { stage: name, more, skip } = leadsTo;
  if (more) {
    return { icon: "scrim", name, note: l10n.getString("standings-more", { ...more }) };
  }
  const note = skip > 0 ? l10n.getString("standings-skip", { count: skip }) : undefined;
  return { icon: "match", name, note };
}

function GroupTitle({ leadsTo }: { readonly leadsTo: LeadsTo | null }) {
  const { l10n } = useLocalization();
  const { icon, name, note } = textOf(l10n, leadsTo);
  return (
    <tr className="border-divider border-b bg-sunken">
      <th scope="rowgroup" colSpan={5} className="h-11 px-2 py-1.5 text-start md:px-3">
        <span className="flex flex-wrap items-center gap-x-2.5">
          <span className="text-muted">
            <Icon name={icon} />
          </span>
          <span className="min-w-0 break-words font-semibold">{name}</span>
          {note && <span className="min-w-0 break-words font-normal text-muted">{note}</span>}
        </span>
      </th>
    </tr>
  );
}

interface LineProps {
  readonly line: TableLine;
  readonly page: TournamentPage;
}

function Line({ line, page }: LineProps) {
  const { l10n } = useLocalization();
  const team = page.teams[line.team];
  const isYours = line.team === page.yours;
  return (
    <tr className={`border-divider border-b last:border-b-0 ${isYours ? MARKED : ""}`}>
      <td className={PLACE}>{line.place}</td>
      <th scope="row" className="h-11 text-start font-semibold">
        <span className="flex min-w-0 items-center gap-2.5">
          <Crest logo={team?.logo} size="row" />
          <span className="min-w-0 break-words">{team?.name}</span>
          {isYours && <span className="sr-only">{l10n.getString("standings-yours")}</span>}
        </span>
      </th>
      <td className={NUMBER}>{line.won}</td>
      <td className={NUMBER}>{line.lost}</td>
      <td className={LAST}>
        {line.last.length > 0 && (
          <LastFive results={line.last.map((won) => (won ? "won" : "lost"))} />
        )}
      </td>
    </tr>
  );
}
