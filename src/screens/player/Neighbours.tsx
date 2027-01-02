// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import type { PlayerPage, Teammate } from "../../bindings";
import { Icon } from "../../components/ui/Icon";
import { PlayerPicture } from "../../components/ui/PlayerPicture";
import type { usePlayerPictures } from "../../hooks/usePictures";
import { playerAddress } from "../../lib/address";

interface NeighboursProps {
  readonly player: Pick<PlayerPage, "before" | "after">;
  readonly withPictures: ReturnType<typeof usePlayerPictures>;
}

/** The players before and after this one, in the order of the team. */
export function Neighbours({ player: { before, after }, withPictures }: NeighboursProps) {
  const { l10n } = useLocalization();
  if (!before && !after) {
    return null;
  }
  const link = (mate: Teammate, icon: "left" | "right", label: string) =>
    withPictures([mate]).map(({ id, nickname, picture }) => (
      <a
        key={id}
        href={playerAddress(id)}
        aria-label={label}
        className={`flex min-h-11 min-w-11 items-center justify-center gap-2 px-2 text-link hover:bg-active ${icon === "right" ? "flex-row-reverse" : ""}`}
      >
        <Icon name={icon} />
        {/* A phone only has room for the arrows. */}
        <span className="hidden items-center gap-2 sm:flex">
          <PlayerPicture id={id} picture={picture} />
          {nickname}
        </span>
      </a>
    ));
  return (
    <nav
      aria-label={l10n.getString("player-others")}
      className="-my-2 ms-auto flex flex-wrap gap-2"
    >
      {before && link(before, "left", l10n.getString("player-before", { player: before.nickname }))}
      {after && link(after, "right", l10n.getString("player-after", { player: after.nickname }))}
    </nav>
  );
}
