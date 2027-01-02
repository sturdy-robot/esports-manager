// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import type { ReactNode } from "react";
import { playerAddress } from "../../lib/address";
import { type Pictured, PlayerPicture } from "./PlayerPicture";

interface PlayerLinkProps extends Pictured {
  readonly nickname: string;
}

/** A picture and a name that open the player's page, as in a table's first cell. */
export function PlayerLink({ id, picture, nickname }: PlayerLinkProps) {
  return (
    <a
      href={playerAddress(id)}
      className="inline-flex min-h-11 min-w-11 max-w-full items-center gap-2 hover:underline"
    >
      <PlayerPicture id={id} picture={picture} />
      <span className="min-w-0 break-words">{nickname}</span>
    </a>
  );
}

interface PlayerInTextProps {
  readonly id: string;
  /** Their name. A message gives it, so it can stay empty. */
  readonly children?: ReactNode;
  /** On its own it looks as in a table, without the colour of a link. */
  readonly isAlone?: boolean;
}

/** The same in a sentence. It takes no room from the lines around it. */
export function PlayerInText({ id, children, isAlone = false }: PlayerInTextProps) {
  return (
    <a
      href={playerAddress(id)}
      className={`-my-3 inline-block min-w-11 max-w-full py-3 hover:underline ${isAlone ? "" : "text-link"}`}
    >
      {children}
    </a>
  );
}
