// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useState } from "react";
import { pickFor } from "../../lib/pick";
import { Portrait } from "./Portrait";
import { HAIR, Silhouette } from "./Silhouette";

const SIZES = {
  text: "size-5",
  row: "size-7",
  list: "size-9",
  message: "size-14",
  card: "size-22",
} as const;

/** What shows a player's picture, apart from its size. */
export interface Pictured {
  readonly id: string;
  /** Its address. `null` means none, and nothing means it isn't known yet. */
  readonly picture?: string | null | undefined;
}

interface PlayerPictureProps extends Pictured {
  readonly size?: keyof typeof SIZES;
}

/** Always beside the player's name. Without a picture, a silhouette. */
export function PlayerPicture({ id, picture, size = "row" }: PlayerPictureProps) {
  const [broken, setBroken] = useState<string>();
  if (picture === undefined) {
    return <span aria-hidden="true" className={`shrink-0 bg-meter-track ${SIZES[size]}`} />;
  }
  if (picture !== null && picture !== broken) {
    return <Portrait src={picture} size={SIZES[size]} onError={() => setBroken(picture)} />;
  }
  return <Silhouette hair={pickFor(id, HAIR)} size={SIZES[size]} />;
}
