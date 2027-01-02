// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import type { Message, MessageEnding } from "../../bindings";
import { useSquadPictures } from "../../hooks/usePictures";
import { gameDay } from "../../lib/dates";
import { type Column, DataTable } from "../ui/DataTable";
import { Icon } from "../ui/Icon";
import { PlayerLink } from "../ui/PlayerLink";

type Ended = Message & { readonly ending: MessageEnding };

const hasEnded = (message: Message): message is Ended => Boolean(message.ending);

interface EndedTalksProps {
  readonly label: string;
  readonly messages: readonly Message[];
  /** On a player's own page, every talk is with them. */
  readonly hasPlayer?: boolean;
}

/** The talks that are over, and what came of each. */
export function EndedTalks({ label, messages, hasPlayer = true }: EndedTalksProps) {
  const { l10n } = useLocalization();
  const withPictures = useSquadPictures();
  const from = ({ player }: Ended) => {
    const [pictured] = withPictures([player]);
    return pictured && <PlayerLink {...pictured} />;
  };
  const about = ({ topic, rival }: Ended) =>
    l10n.getString("message-topic", { topic, rival: rival.name });
  const when = ({ ending }: Ended) => l10n.getString("message-day", { day: gameDay(ending.day) });
  const result = ({ ending }: Ended) =>
    l10n.getString("message-result", { outcome: ending.outcome });
  const day: Column<Ended> = { name: l10n.getString("message-when"), cell: when };
  const facts: readonly Column<Ended>[] = [
    { name: l10n.getString("message-about"), cell: about },
    { name: l10n.getString("message-answer"), cell: (row) => <Answer ending={row.ending} /> },
  ];
  const outcome: Column<Ended> = { name: l10n.getString("message-outcome-title"), cell: result };
  return (
    <DataTable
      label={label}
      rows={messages.filter(hasEnded)}
      keyOf={({ number }) => String(number)}
      columns={
        hasPlayer
          ? [{ name: l10n.getString("message-from"), cell: from }, ...facts, day, outcome]
          : [day, ...facts, outcome]
      }
      compact={(row) => (
        <div className="flex flex-col gap-1">
          <div className="flex flex-wrap items-center justify-between gap-x-4 font-semibold">
            {hasPlayer ? from(row) : about(row)}
            <span className="font-normal text-muted">{when(row)}</span>
          </div>
          {hasPlayer && <p className="text-muted">{about(row)}</p>}
          <div className="flex flex-wrap gap-x-4">
            <Answer ending={row.ending} />
            <span>{result(row)}</span>
          </div>
        </div>
      )}
    />
  );
}

function Answer({ ending: { approach } }: { readonly ending: MessageEnding }) {
  const { l10n } = useLocalization();
  return (
    <span className={`inline-flex items-center gap-2 align-middle ${approach ? "" : "text-muted"}`}>
      {approach && <Icon name={approach} />}
      {l10n.getString("message-answered", { approach: approach ?? "none" })}
    </span>
  );
}
