// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import type { ReactNode } from "react";
import type { MoraleStep } from "../../bindings";
import type { IconName } from "./icons";
import { Morale } from "./Morale";
import { Ovr } from "./Ovr";
import { PlayerInText } from "./PlayerLink";
import { type Pictured, PlayerPicture } from "./PlayerPicture";
import { RoleIcon } from "./RoleIcon";

/** Players as cards, side by side while there is room. */
export function PlayerDeck({
  label,
  children,
}: {
  readonly label: string;
  readonly children: ReactNode;
}) {
  return (
    <ul
      aria-label={label}
      className="grid grid-cols-[repeat(auto-fill,minmax(min(100%,12.5rem),1fr))] gap-4"
    >
      {children}
    </ul>
  );
}

interface PlayerCardProps extends Pictured {
  readonly nickname: string;
  readonly role: { readonly icon: IconName; readonly word: string };
  readonly ovr: number;
  readonly morale: MoraleStep;
}

/** A player in the cards view, inside a `PlayerDeck`. */
export function PlayerCard({ id, picture, nickname, role, ovr, morale }: PlayerCardProps) {
  const { l10n } = useLocalization();
  return (
    <li className="flex min-w-0 flex-col gap-3 bg-raised p-4">
      <div className="flex flex-wrap justify-between gap-2">
        <PlayerPicture id={id} picture={picture} size="card" />
        <dl className="text-end">
          <dt className="text-muted">{l10n.getString("player-ovr")}</dt>
          <dd className="text-page">
            <Ovr value={ovr} />
          </dd>
        </dl>
      </div>
      <div className="flex flex-wrap items-center justify-between gap-x-3 gap-y-1">
        <h3 className="min-w-0 break-words font-semibold text-card">
          <PlayerInText id={id} isAlone>
            {nickname}
          </PlayerInText>
        </h3>
        <RoleIcon {...role} />
      </div>
      <dl className="border-divider border-t pt-2">
        <dt className="text-muted">{l10n.getString("player-morale")}</dt>
        <dd className="mt-1">
          <Morale level={morale} />
        </dd>
      </dl>
    </li>
  );
}
