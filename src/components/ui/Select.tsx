// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { Select as Radix } from "radix-ui";
import { Field, type FieldWords } from "./Field";
import { Icon } from "./Icon";

interface Option {
  readonly value: string;
  readonly label: string;
  /** The label's language, when it differs from the screen's. */
  readonly lang?: string;
}

interface SelectProps extends FieldWords {
  readonly value: string;
  readonly options: readonly Option[];
  readonly onChange: (value: string) => void;
}

/** One of up to about ten fixed options. */
export function Select({ value, options, onChange, ...field }: SelectProps) {
  return (
    <Field {...field}>
      {(words) => (
        <Radix.Root value={value} onValueChange={onChange}>
          <Radix.Trigger
            {...words}
            className="flex min-h-11 items-center justify-between gap-4 border border-control bg-base-surface px-3 text-start hover:bg-active"
          >
            <Radix.Value />
            <Icon name="expand" />
          </Radix.Trigger>
          <Radix.Portal>
            <Radix.Content
              position="popper"
              className="z-10 border border-control bg-raised text-primary"
            >
              <Radix.Viewport>
                {options.map((option) => (
                  <Radix.Item
                    key={option.value}
                    value={option.value}
                    lang={option.lang}
                    // The list clips anything outside a row, so the focus ring goes inside.
                    className="-outline-offset-2 flex min-h-11 items-center justify-between gap-4 px-3 data-[state=checked]:font-semibold data-highlighted:bg-active"
                  >
                    <Radix.ItemText>{option.label}</Radix.ItemText>
                    <Radix.ItemIndicator>
                      <Icon name="done" />
                    </Radix.ItemIndicator>
                  </Radix.Item>
                ))}
              </Radix.Viewport>
            </Radix.Content>
          </Radix.Portal>
        </Radix.Root>
      )}
    </Field>
  );
}
