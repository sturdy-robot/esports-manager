// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import type { ChosenPicture } from "../../bindings";
import { Portrait } from "./Portrait";
import { HAIR, Silhouette } from "./Silhouette";

const FILES = import.meta.glob<string>("../../assets/coaches/*.webp", {
  eager: true,
  import: "default",
});

const SIZES = { list: "size-10", choice: "size-16" } as const;

interface CoachPictureProps {
  /** One that comes with the game, such as `picture:coach_1`, or the user's own. */
  readonly picture: ChosenPicture;
  readonly size: keyof typeof SIZES;
}

/** The user's coach, always beside words. */
export function CoachPicture({ picture, size }: CoachPictureProps) {
  if (picture.own !== undefined) {
    return <Portrait src={picture.own} size={SIZES[size]} />;
  }
  const name = picture.drawn.replace("picture:", "");
  const file = FILES[`../../assets/coaches/${name}.webp`];
  if (file !== undefined) {
    return <Portrait src={file} size={SIZES[size]} />;
  }
  const hair = HAIR[Number(name.replace("silhouette_", "")) - 1] ?? HAIR[0];
  return <Silhouette hair={hair} size={SIZES[size]} />;
}
