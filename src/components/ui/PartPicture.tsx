// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useEffect, useRef } from "react";
import type { Part } from "../../bindings";
import { drawPart } from "./shrink";

const SIZES = { list: "size-10", page: "aspect-square w-24 max-w-full md:w-40" } as const;

interface PartPictureProps {
  /** The photo, once it is loaded. */
  readonly image: HTMLImageElement | undefined;
  /** The part to show, in the pixels of `image`. */
  readonly part: Part;
  readonly size: keyof typeof SIZES;
}

/** A square part of a photo as the game will show it, always beside words. */
export function PartPicture({ image, part, size }: PartPictureProps) {
  const canvas = useRef<HTMLCanvasElement>(null);
  const { left, top, side } = part;
  useEffect(() => {
    if (image && canvas.current) {
      drawPart(canvas.current, image, { left, top, side });
    }
  }, [image, left, top, side]);
  return <canvas ref={canvas} className={`shrink-0 ${SIZES[size]}`} />;
}
