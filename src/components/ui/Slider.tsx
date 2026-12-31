// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { Slider as Radix } from "radix-ui";

interface SliderProps {
  /** The id of the words that name it. */
  readonly labelledBy: string;
  readonly value: number;
  readonly least: number;
  readonly most: number;
  /** What the value means, for screen readers. */
  readonly valueText: string;
  readonly onChange: (value: number) => void;
}

/** A key moves it by one of these, so each press shows. */
const MOST_STEPS = 100;

/** An amount that the user finds by looking at what it does. */
export function Slider({ labelledBy, value, least, most, valueText, onChange }: SliderProps) {
  const isFixed = least >= most;
  const steps = isFixed ? 1 : Math.min(MOST_STEPS, most - least);
  const size = (most - least) / steps;
  return (
    <Radix.Root
      value={[isFixed ? 0 : (value - least) / size]}
      max={steps}
      disabled={isFixed}
      onValueChange={([step = 0]) => onChange(Math.round(least + step * size))}
      className="relative flex h-11 min-w-0 grow cursor-pointer touch-none select-none items-center"
    >
      <Radix.Track className="relative h-1.5 grow bg-meter-track">
        <Radix.Range className="absolute h-full bg-link" />
      </Radix.Track>
      <Radix.Thumb
        aria-labelledby={labelledBy}
        aria-valuetext={valueText}
        className="block h-6 w-3 bg-link"
      />
    </Radix.Root>
  );
}
