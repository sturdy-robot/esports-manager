// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { pickFor } from "../../lib/pick";

const HAIR = [
  "M29 37 C27 20 36 10 49 10 C62 10 69 20 67 37 L63 29 C56 29 48 27 44 23 C41 28 35 30 33 30 Z",
  "M27 46 C24 18 36 8 48 8 C60 8 72 18 69 46 L64 30 C54 24 42 24 32 30 Z",
  "M30 30 C31 15 40 11 48 11 C56 11 65 15 66 30 C60 24 54 22 48 22 C42 22 36 24 30 30 Z",
  "M26 62 C20 24 34 8 48 8 C62 8 76 24 70 62 L64 60 V32 C58 30 50 26 46 20 C42 28 36 31 32 32 V60 Z",
  "M28 34 L27 18 L36 20 L38 9 L47 15 L56 8 L59 18 L69 17 L67 34 C60 27 54 25 48 25 C42 25 36 27 28 34 Z",
] as const;

const SIZES = { row: "size-7", list: "size-9", card: "size-22" } as const;

interface PlayerPictureProps {
  readonly id: string;
  readonly size?: keyof typeof SIZES;
}

/** A silhouette, always beside the player's name. Packages have no pictures yet. */
export function PlayerPicture({ id, size = "row" }: PlayerPictureProps) {
  return (
    <svg aria-hidden="true" viewBox="0 0 96 96" className={`shrink-0 ${SIZES[size]}`}>
      <rect width="96" height="96" className="fill-meter-track" />
      <path d="M12 96 C12 72 28 66 40 63 V54 H56 V63 C68 66 84 72 84 96 Z" className="fill-muted" />
      <path
        d="M31 36 C31 22 38 15 48 15 C58 15 65 22 65 36 C65 50 57 60 48 60 C39 60 31 50 31 36 Z"
        className="fill-meter"
      />
      <path d={pickFor(id, HAIR)} className="fill-control" />
    </svg>
  );
}
