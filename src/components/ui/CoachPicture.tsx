// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { Portrait } from "./Portrait";
import { HAIR, Silhouette } from "./Silhouette";

const FILES = import.meta.glob<string>("../../assets/coaches/*.webp", {
  eager: true,
  import: "default",
});

const SIZES = { list: "size-10", choice: "size-16" } as const;

interface CoachPictureProps {
  /** Such as `picture:coach_1` or `picture:silhouette_1`. */
  readonly id: string;
  readonly size: keyof typeof SIZES;
}

/** The user's coach, always beside words. */
export function CoachPicture({ id, size }: CoachPictureProps) {
  const name = id.replace("picture:", "");
  const file = FILES[`../../assets/coaches/${name}.webp`];
  if (file !== undefined) {
    return <Portrait src={file} size={SIZES[size]} />;
  }
  const hair = HAIR[Number(name.replace("silhouette_", "")) - 1] ?? HAIR[0];
  return <Silhouette hair={hair} size={SIZES[size]} />;
}
