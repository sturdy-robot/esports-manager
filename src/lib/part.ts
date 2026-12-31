// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import type { Part, Photo } from "../bindings";

/** The sides of a photo, and the shortest side of a part. All are real pixels. */
type Sides = Pick<Photo, "width" | "height" | "least">;

const within = (value: number, least: number, most: number) =>
  Math.min(Math.max(value, least), most);

/** Puts a square as near to a place as the edges allow, on whole pixels. */
function at({ width, height }: Sides, side: number, left: number, top: number): Part {
  return {
    left: within(Math.round(left), 0, width - side),
    top: within(Math.round(top), 0, height - side),
    side,
  };
}

export function largestSide({ width, height }: Sides): number {
  return Math.min(width, height);
}

/** The largest square, in the middle. */
export function firstPart(photo: Sides): Part {
  const side = largestSide(photo);
  return at(photo, side, (photo.width - side) / 2, (photo.height - side) / 2);
}

/** How far a key or a button moves the square. */
export function stepOf(photo: Sides): number {
  return Math.max(1, Math.round(largestSide(photo) / 40));
}

export function moveBy(photo: Sides, part: Part, right: number, down: number): Part {
  return at(photo, part.side, part.left + right, part.top + down);
}

/** Moves the middle of the square to a place. */
export function moveMiddle(photo: Sides, { side }: Part, x: number, y: number): Part {
  return at(photo, side, x - side / 2, y - side / 2);
}

/** Changes the size around the middle. */
export function resize(photo: Sides, part: Part, wanted: number): Part {
  const side = within(Math.round(wanted), photo.least, largestSide(photo));
  const less = (part.side - side) / 2;
  return at(photo, side, part.left + less, part.top + less);
}

export interface Corner {
  readonly isRight: boolean;
  readonly isBottom: boolean;
}

/** Changes the size by one corner. The opposite one stays where it is. */
export function pullCorner(
  photo: Sides,
  part: Part,
  { isRight, isBottom }: Corner,
  x: number,
  y: number,
): Part {
  const still = {
    x: isRight ? part.left : part.left + part.side,
    y: isBottom ? part.top : part.top + part.side,
  };
  const wanted = Math.max(
    isRight ? x - still.x : still.x - x,
    isBottom ? y - still.y : still.y - y,
  );
  const room = Math.min(
    isRight ? photo.width - still.x : still.x,
    isBottom ? photo.height - still.y : still.y,
  );
  const side = within(Math.round(wanted), photo.least, room);
  return at(photo, side, isRight ? still.x : still.x - side, isBottom ? still.y : still.y - side);
}
