// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { RadioGroup as Radix } from "radix-ui";
import type { ControlWords } from "./Field";

interface SegmentedChoiceProps<Value extends string> {
  readonly words: ControlWords;
  readonly value: Value;
  readonly options: readonly { readonly value: Value; readonly label: string }[];
  readonly onChange: (value: Value) => void;
}

/** Two to four short options that apply at once. More than that is a `Select`. */
export function SegmentedChoice<Value extends string>({
  words,
  value,
  options,
  onChange,
}: SegmentedChoiceProps<Value>) {
  return (
    <Radix.Root
      {...words}
      value={value}
      onValueChange={onChange}
      className="inline-flex max-w-full flex-wrap border border-control"
    >
      {options.map((option) => (
        <Radix.Item
          key={option.value}
          value={option.value}
          className="min-h-11 grow border-transparent border-b-3 px-4 pt-0.75 hover:bg-active data-[state=checked]:border-link data-[state=checked]:bg-active data-[state=checked]:font-semibold"
        >
          {option.label}
        </Radix.Item>
      ))}
    </Radix.Root>
  );
}
