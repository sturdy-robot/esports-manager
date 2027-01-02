// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { Localized, useLocalization } from "@fluent/react";
import type { Message } from "../../bindings";
import { useSquadPictures } from "../../hooks/usePictures";
import { messageAddress } from "../../lib/address";
import { MARKED } from "../ui/marked";
import { PlayerPicture } from "../ui/PlayerPicture";

interface MessageRowProps {
  readonly message: Message;
  /** Beside the list, a line marks it. */
  readonly isOpen?: boolean;
}

/** Who a message is from and what it is about. It opens the message. */
export function MessageRow({ message, isOpen = false }: MessageRowProps) {
  const { l10n } = useLocalization();
  const [player] = useSquadPictures()([message.player]);
  const { number, topic, rival } = message;
  return (
    <a
      href={messageAddress(number)}
      aria-current={isOpen ? "page" : undefined}
      className={`flex min-h-11 items-center gap-3 py-3 ps-3.25 pe-4 hover:bg-active ${isOpen ? MARKED : "border-transparent border-s-3"}`}
    >
      {player && <PlayerPicture id={player.id} picture={player.picture} size="list" />}
      <span className="min-w-0 break-words">
        <Localized
          id="message-wants-to-talk"
          vars={{ player: message.player.nickname }}
          elems={{ player: <span /> }}
        >
          <span className="block font-semibold" />
        </Localized>{" "}
        <span className="block text-muted">
          {l10n.getString("message-topic", { topic, rival: rival.name })}
        </span>
      </span>
    </a>
  );
}
