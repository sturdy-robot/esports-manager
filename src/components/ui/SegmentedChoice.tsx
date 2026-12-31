// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { RadioGroup as Radix } from "radix-ui";
import type { ControlWords } from "./Field";
import { Icon } from "./Icon";
import type { IconName } from "./icons";

interface SegmentedChoiceProps<Value extends string> {
  /** What a `Field` gives, or a name when no label is visible. */
  readonly words: ControlWords | { readonly "aria-label": string };
  readonly value: Value;
  readonly options: readonly {
    readonly value: Value;
    readonly label: string;
    readonly icon?: IconName;
  }[];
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
          className="inline-flex min-h-11 max-w-full grow items-center justify-center gap-2 border-transparent border-b-3 px-4 pt-0.75 hover:bg-active data-[state=checked]:border-link data-[state=checked]:bg-active data-[state=checked]:font-semibold"
        >
          {option.icon && <Icon name={option.icon} />}
          <span className="min-w-0 break-words">{option.label}</span>
        </Radix.Item>
      ))}
    </Radix.Root>
  );
}
