// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { type PointerEvent, useRef } from "react";
import type { Part, Photo } from "../bindings";
import { type Corner, moveBy, moveMiddle, pullCorner } from "../lib/part";

/** What a finger or a mouse does to the square when it goes to a place. */
type Pull = (x: number, y: number) => Part;

/**
 * Lets a finger or a mouse move the square of a photo, or pull a corner of it.
 * The props go on an element that is exactly as large as the photo. A corner
 * says which one of `corners` it is in `data-corner`.
 */
export function usePhotoPull(
  photo: Photo,
  part: Part,
  corners: readonly Corner[],
  onChange: (part: Part) => void,
) {
  const pull = useRef<Pull>(undefined);

  const placeOf = ({ currentTarget, clientX, clientY }: PointerEvent) => {
    const box = currentTarget.getBoundingClientRect();
    const scale = photo.width / box.width;
    return { x: (clientX - box.left) * scale, y: (clientY - box.top) * scale };
  };

  function onPointerDown(event: PointerEvent<HTMLDivElement>): void {
    const { x, y } = placeOf(event);
    const target = event.target as HTMLElement;
    const { corner: place } = target.dataset;
    const corner = place === undefined ? undefined : corners[Number(place)];
    if (corner) {
      pull.current = (toX, toY) => pullCorner(photo, part, corner, toX, toY);
    } else {
      // A press beside the square brings it there first.
      const isInside = target.closest("button") !== null;
      const from = isInside ? part : moveMiddle(photo, part, x, y);
      pull.current = (toX, toY) => moveBy(photo, from, toX - x, toY - y);
      onChange(from);
    }
    event.currentTarget.setPointerCapture(event.pointerId);
  }

  function onPointerMove(event: PointerEvent<HTMLDivElement>): void {
    if (pull.current) {
      const { x, y } = placeOf(event);
      onChange(pull.current(x, y));
    }
  }

  const stop = () => {
    pull.current = undefined;
  };
  return { onPointerDown, onPointerMove, onPointerUp: stop, onPointerCancel: stop };
}
