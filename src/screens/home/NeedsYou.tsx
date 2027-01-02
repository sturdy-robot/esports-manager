// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { Localized, useLocalization } from "@fluent/react";
import { AnswerGroup } from "../../components/inbox/AnswerGroup";
import { Known } from "../../components/inbox/Known";
import { MessageRow } from "../../components/inbox/MessageRow";
import { Card } from "../../components/ui/Card";
import { PlayerInText } from "../../components/ui/PlayerLink";
import { PlayerPicture } from "../../components/ui/PlayerPicture";
import { useInbox } from "../../hooks/useInbox";
import { useSquadPictures } from "../../hooks/usePictures";
import { INBOX, messageAddress, open } from "../../lib/address";

/** The messages that wait for an answer. Without any, it isn't there. */
export function NeedsYou() {
  const { l10n } = useLocalization();
  const withPictures = useSquadPictures();
  const [first, ...others] = useInbox().data?.open ?? [];
  if (!first) {
    return null;
  }
  const [player] = withPictures([first.player]);
  const { topic, wording, rival } = first;
  return (
    <Card
      title={l10n.getString("inbox-open")}
      link={{ label: l10n.getString("place-inbox"), href: INBOX }}
    >
      <div className="flex items-start gap-3">
        {player && <PlayerPicture id={player.id} picture={player.picture} size="list" />}
        <div className="flex min-w-0 flex-col gap-1 break-words">
          <Localized
            id="message-wants-to-talk"
            vars={{ player: first.player.nickname }}
            elems={{ player: <PlayerInText id={first.player.id} /> }}
          >
            <p className="font-semibold" />
          </Localized>
          <p className="text-card">
            {l10n.getString("message-opening", { topic, wording, rival: rival.name })}
          </p>
          <Known player={first.player} trust={first.player.trust} />
        </div>
      </div>
      {/* What came of it is on the message's own page. */}
      <AnswerGroup message={first} onAnswered={() => open(messageAddress(first.number))} />
      {others.length > 0 && (
        <ul className="-mx-4 -mb-2">
          {others.map((message) => (
            <li key={message.number} className="border-divider border-t">
              <MessageRow message={message} />
            </li>
          ))}
        </ul>
      )}
    </Card>
  );
}
