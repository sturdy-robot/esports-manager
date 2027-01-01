// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import type { Message, MessageEnding } from "../../bindings";
import { type Column, DataTable } from "../../components/ui/DataTable";
import { Icon } from "../../components/ui/Icon";
import { PlayerName } from "../../components/ui/PlayerRow";
import { EmptyState } from "../../components/ui/States";
import { useSquadPictures } from "../../hooks/usePictures";
import { gameDay } from "../../lib/dates";

type Ended = Message & { readonly ending: MessageEnding };

const hasEnded = (message: Message): message is Ended => Boolean(message.ending);

/** The messages that are over, and what came of each. */
export function Answered({ messages }: { readonly messages: readonly Message[] }) {
  const { l10n } = useLocalization();
  const withPictures = useSquadPictures();
  const rows = messages.filter(hasEnded);
  if (rows.length === 0) {
    return (
      <div className="bg-raised px-5 py-2">
        <EmptyState
          title={l10n.getString("inbox-none-answered")}
          help={l10n.getString("inbox-none-answered-help")}
        />
      </div>
    );
  }
  const from = ({ player }: Ended) => {
    const [pictured] = withPictures([player]);
    return pictured && <PlayerName {...pictured} />;
  };
  const about = ({ topic, rival }: Ended) =>
    l10n.getString("message-topic", { topic, rival: rival.name });
  const when = ({ ending }: Ended) => l10n.getString("message-day", { day: gameDay(ending.day) });
  const result = ({ ending }: Ended) =>
    l10n.getString("message-result", { outcome: ending.outcome });
  const columns: [Column<Ended>, ...Column<Ended>[]] = [
    { name: l10n.getString("message-from"), cell: from },
    { name: l10n.getString("message-about"), cell: about },
    { name: l10n.getString("message-answer"), cell: (row) => <Answer ending={row.ending} /> },
    { name: l10n.getString("message-when"), cell: when },
    { name: l10n.getString("message-outcome-title"), cell: result },
  ];
  return (
    <div className="bg-raised px-5 py-4">
      <DataTable
        label={l10n.getString("inbox-answered")}
        rows={rows}
        keyOf={({ number }) => String(number)}
        columns={columns}
        compact={(row) => (
          <div className="flex flex-col gap-1">
            <div className="flex flex-wrap items-center justify-between gap-x-4 font-semibold">
              {from(row)}
              <span className="font-normal text-muted">{when(row)}</span>
            </div>
            <p className="text-muted">{about(row)}</p>
            <div className="flex flex-wrap gap-x-4">
              <Answer ending={row.ending} />
              <span>{result(row)}</span>
            </div>
          </div>
        )}
      />
    </div>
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
