// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import type { Part } from "../../bindings";

/** Draws a square picture at half its side. */
function halve(picture: CanvasImageSource, side: number): HTMLCanvasElement {
  const canvas = document.createElement("canvas");
  canvas.width = Math.floor(side / 2);
  canvas.height = canvas.width;
  canvas.getContext("2d")?.drawImage(picture, 0, 0, canvas.width, canvas.height);
  return canvas;
}

/**
 * The address of a copy close to the size on the screen, or nothing when the
 * picture is already close to it. The web view on Linux skips most pixels when
 * it makes a picture much smaller, so a portrait in a list looks grainy. No
 * pixel is lost when each step halves it.
 */
export function shrink(picture: HTMLImageElement): string | undefined {
  const wanted = picture.clientWidth * window.devicePixelRatio;
  const canHalve = (side: number) => wanted > 0 && side / 2 >= wanted;
  let side = picture.naturalWidth;
  // The web view draws shapes at any size.
  if (picture.src.startsWith("data:image/svg") || !canHalve(side)) {
    return;
  }
  let small = halve(picture, side);
  for (side = small.width; canHalve(side); side = small.width) {
    small = halve(small, side);
  }
  return small.toDataURL();
}

/**
 * Draws a square part of a picture, as sharp as `shrink` makes it. The part is
 * in the picture's own pixels.
 */
export function drawPart(
  target: HTMLCanvasElement,
  picture: HTMLImageElement,
  { left, top, side }: Part,
): void {
  const wanted = Math.round(target.clientWidth * window.devicePixelRatio);
  target.width = wanted;
  target.height = wanted;
  let small = document.createElement("canvas");
  small.width = Math.round(side);
  small.height = small.width;
  small
    .getContext("2d")
    ?.drawImage(picture, left, top, side, side, 0, 0, small.width, small.height);
  while (wanted > 0 && small.width / 2 >= wanted) {
    small = halve(small, small.width);
  }
  target.getContext("2d")?.drawImage(small, 0, 0, wanted, wanted);
}
