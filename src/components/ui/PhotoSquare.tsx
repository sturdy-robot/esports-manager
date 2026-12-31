// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import type { CSSProperties, KeyboardEvent } from "react";
import type { Part, Photo } from "../../bindings";
import { usePhotoPull } from "../../hooks/usePhotoPull";
import { type Corner, moveBy, stepOf } from "../../lib/part";

interface PhotoSquareProps {
  readonly photo: Photo;
  readonly part: Part;
  /** What the square is, and which keys move it. */
  readonly label: string;
  readonly onChange: (part: Part) => void;
}

const ARROWS: Readonly<Record<string, readonly [number, number]>> = {
  ArrowLeft: [-1, 0],
  ArrowRight: [1, 0],
  ArrowUp: [0, -1],
  ArrowDown: [0, 1],
};

const CORNERS: readonly (Corner & { readonly look: string; readonly place: CSSProperties })[] = [
  { isRight: false, isBottom: false, look: "cursor-nwse-resize", place: { left: 0, top: 0 } },
  { isRight: true, isBottom: false, look: "cursor-nesw-resize", place: { right: 0, top: 0 } },
  { isRight: false, isBottom: true, look: "cursor-nesw-resize", place: { left: 0, bottom: 0 } },
  { isRight: true, isBottom: true, look: "cursor-nwse-resize", place: { right: 0, bottom: 0 } },
];

const percent = (value: number, whole: number) => `${(100 * value) / whole}%`;

/**
 * A photo with the square part that the user keeps. They drag the square or a
 * corner, press where its middle should be, or use the arrow keys.
 */
export function PhotoSquare({ photo, part, label, onChange }: PhotoSquareProps) {
  const pulls = usePhotoPull(photo, part, CORNERS, onChange);

  function press(event: KeyboardEvent): void {
    const arrow = ARROWS[event.key];
    if (arrow) {
      event.preventDefault();
      const step = stepOf(photo);
      onChange(moveBy(photo, part, arrow[0] * step, arrow[1] * step));
    }
  }

  const { width, height } = photo;
  return (
    <div className="flex justify-center bg-photo-edge">
      <div
        {...pulls}
        className="relative cursor-crosshair touch-none select-none overflow-hidden [--tallest:min(22.5rem,45dvh)]"
        style={{
          aspectRatio: `${width} / ${height}`,
          width: `min(100%, calc(var(--tallest) * ${width / height}))`,
        }}
      >
        <img src={photo.preview} alt="" draggable={false} className="size-full" />
        <button
          type="button"
          aria-label={label}
          onKeyDown={press}
          className="absolute cursor-move border-2 border-photo-line shadow-[0_0_0_100vmax] shadow-photo-edge/70 outline-none ring-1 ring-photo-edge focus-visible:border-4 focus-visible:border-photo-focus"
          style={{
            left: percent(part.left, width),
            top: percent(part.top, height),
            width: percent(part.side, width),
            height: percent(part.side, height),
          }}
        >
          {CORNERS.map(({ isRight, isBottom, look, place }, corner) => (
            <span
              key={`${isRight} ${isBottom}`}
              data-corner={corner}
              className={`absolute size-3.5 bg-photo-line ring-1 ring-photo-edge ${look}`}
              style={place}
            />
          ))}
        </button>
      </div>
    </div>
  );
}
