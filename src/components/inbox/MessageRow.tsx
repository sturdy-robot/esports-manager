// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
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
        <span className="block font-semibold">
          {l10n.getString("message-wants-to-talk", { player: message.player.nickname })}
        </span>{" "}
        <span className="block text-muted">
          {l10n.getString("message-topic", { topic, rival: rival.name })}
        </span>
      </span>
    </a>
  );
}
