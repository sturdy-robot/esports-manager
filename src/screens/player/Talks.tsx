// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { Localized, useLocalization } from "@fluent/react";
import type { Message, OwnPlayer, PlayerPage } from "../../bindings";
import { AnswerGroup } from "../../components/inbox/AnswerGroup";
import { EndedTalks } from "../../components/inbox/EndedTalks";
import { Known } from "../../components/inbox/Known";
import { Card } from "../../components/ui/Card";
import { EmptyState } from "../../components/ui/States";
import { messageAddress, open } from "../../lib/address";
import { gameDay } from "../../lib/dates";

interface TalksProps {
  readonly player: PlayerPage;
  readonly own: OwnPlayer;
}

/** What a player of the user's team wants to say, and what they talked about. */
export function Talks({ player, own: { talks, trust } }: TalksProps) {
  const { l10n } = useLocalization();
  return (
    <div className="grid items-start gap-4 @4xl:grid-cols-[minmax(0,3fr)_minmax(0,2fr)]">
      <div className="flex min-w-0 flex-col gap-4">
        {talks.open.map((message) => (
          <Open key={message.number} message={message} />
        ))}
        <Card title={l10n.getString("player-earlier-talks")}>
          {talks.over.length === 0 ? (
            <EmptyState
              title={l10n.getString("player-talks-none")}
              help={l10n.getString("player-talks-none-help", { player: player.nickname })}
            />
          ) : (
            <EndedTalks
              label={l10n.getString("player-earlier-talks")}
              messages={talks.over}
              hasPlayer={false}
            />
          )}
        </Card>
      </div>
      <Card title={l10n.getString("player-personality")}>
        <Known player={player} trust={trust} />
      </Card>
    </div>
  );
}

function Open({ message }: { readonly message: Message }) {
  const { l10n } = useLocalization();
  const { topic, wording, rival, number } = message;
  return (
    <Card
      title={
        <Localized
          id="message-wants-to-talk"
          vars={{ player: message.player.nickname }}
          elems={{ player: <span /> }}
        >
          <span />
        </Localized>
      }
      detail={
        message.is_last_day
          ? l10n.getString("message-due-today")
          : l10n.getString("message-due-by", { day: gameDay(message.last_day) })
      }
    >
      <p className="break-words text-section">
        {l10n.getString("message-opening", { topic, wording, rival: rival.name })}
      </p>
      {/* What came of it is on the message's own page, as on Home. */}
      <AnswerGroup message={message} onAnswered={() => open(messageAddress(number))} />
    </Card>
  );
}
