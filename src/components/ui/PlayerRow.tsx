// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import type { ReactNode } from "react";
import type { MoraleStep } from "../../bindings";
import type { IconName } from "./icons";
import { Morale } from "./Morale";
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
  /** Only the user's own players show how they feel. */
  readonly morale?: MoraleStep | undefined;
}

/** A player in a list with no room for columns, as on a phone. */
export function PlayerRow({ id, picture, nickname, role, ovr, morale }: PlayerRowProps) {
  const { l10n } = useLocalization();
  return (
    <div className="flex flex-wrap items-center gap-3">
      <PlayerPicture id={id} picture={picture} size="list" />
      <div className="min-w-min max-w-full grow basis-0">
        <p className="break-words font-semibold">{nickname}</p>
        <RoleIcon {...role} />
      </div>
      <div className="ms-auto flex items-center gap-3">
        {morale && (
          <span>
            <span className="sr-only">{l10n.getString("player-morale")} </span>
            <Morale level={morale} />
          </span>
        )}
        <p className="text-name">{ovr}</p>
      </div>
    </div>
  );
}
