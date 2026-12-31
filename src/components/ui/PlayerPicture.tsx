// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { pickFor } from "../../lib/pick";
import { HAIR, Silhouette } from "./Silhouette";

const SIZES = { row: "size-7", list: "size-9", card: "size-22" } as const;

interface PlayerPictureProps {
  readonly id: string;
  readonly size?: keyof typeof SIZES;
}

/** A silhouette, always beside the player's name. Packages have no pictures yet. */
export function PlayerPicture({ id, size = "row" }: PlayerPictureProps) {
  return <Silhouette hair={pickFor(id, HAIR)} size={SIZES[size]} />;
}
