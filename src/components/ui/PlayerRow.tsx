// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import type { ReactNode } from "react";
import type { IconName } from "./icons";
import { type Pictured, PlayerPicture } from "./PlayerPicture";
import { RoleIcon } from "./RoleIcon";

interface PlayerNameProps extends Pictured {
  readonly nickname: string;
}

/** A picture and a name, for a table's first cell. */
export function PlayerName({ id, picture, nickname }: PlayerNameProps) {
  return (
    <span className="flex items-center gap-2">
      <PlayerPicture id={id} picture={picture} />
      <span className="min-w-0 break-words">{nickname}</span>
    </span>
  );
}

interface PlayerRowProps extends PlayerNameProps {
  readonly role: { readonly icon: IconName; readonly word: string };
  /** An `Ovr`, or a range in words. */
  readonly ovr: ReactNode;
}

/** A player in a list with no room for columns, as on a phone. */
export function PlayerRow({ id, picture, nickname, role, ovr }: PlayerRowProps) {
  return (
    <div className="flex flex-wrap items-center gap-3">
      <PlayerPicture id={id} picture={picture} size="list" />
      <div className="min-w-min max-w-full grow basis-0">
        <p className="break-words font-semibold">{nickname}</p>
        <RoleIcon {...role} />
      </div>
      <p className="ms-auto text-name">{ovr}</p>
    </div>
  );
}
