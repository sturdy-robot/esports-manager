// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { RadioGroup as Radix } from "radix-ui";
import { type ReactNode, useId } from "react";

interface PicturePickerProps {
  readonly label: string;
  /** Adds a picture. It comes before the others, so nobody has to look for it. */
  readonly children?: ReactNode;
  readonly value: string;
  readonly options: readonly {
    readonly value: string;
    /** What the picture shows. Screen readers say it. */
    readonly name: string;
    readonly picture: ReactNode;
  }[];
  readonly onChange: (value: string) => void;
}

/** One of a set of pictures. */
export function PicturePicker({ label, value, options, onChange, children }: PicturePickerProps) {
  const id = useId();
  return (
    <div className="flex flex-col gap-2">
      <p id={id} className="font-semibold">
        {label}
      </p>
      {children}
      <Radix.Root
        aria-labelledby={id}
        value={value}
        onValueChange={onChange}
        className="flex flex-wrap gap-1"
      >
        {options.map((option) => (
          <Radix.Item
            key={option.value}
            value={option.value}
            aria-label={option.name}
            className="relative border border-transparent p-1 hover:bg-active data-[state=checked]:border-link"
          >
            {option.picture}
            <Radix.Indicator className="absolute inset-x-0 bottom-0 h-1 bg-link" />
          </Radix.Item>
        ))}
      </Radix.Root>
    </div>
  );
}
