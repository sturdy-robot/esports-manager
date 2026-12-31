// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { RadioGroup as Radix } from "radix-ui";
import { Field, type FieldWords } from "./Field";

interface RadioGroupProps<Value extends string> extends FieldWords {
  /** Nothing is selected before the user has chosen. */
  readonly value: Value | undefined;
  readonly options: readonly { readonly value: Value; readonly label: string }[];
  readonly onChange: (value: Value) => void;
}

/** One of a few, in a form that waits for Save. */
export function RadioGroup<Value extends string>({
  value,
  options,
  onChange,
  ...field
}: RadioGroupProps<Value>) {
  return (
    <Field {...field}>
      {(words) => (
        <Radix.Root {...words} value={value ?? null} onValueChange={onChange}>
          {options.map((option) => (
            <label
              key={option.value}
              htmlFor={`${words.id}-${option.value}`}
              className="flex min-h-11 cursor-pointer items-center gap-3"
            >
              <Radix.Item
                id={`${words.id}-${option.value}`}
                value={option.value}
                className="grid size-5.5 shrink-0 place-items-center rounded-full border border-control bg-base-surface data-[state=checked]:border-link data-[state=checked]:bg-action"
              >
                <Radix.Indicator className="size-2.5 rounded-full bg-on-action" />
              </Radix.Item>
              {option.label}
            </label>
          ))}
        </Radix.Root>
      )}
    </Field>
  );
}
