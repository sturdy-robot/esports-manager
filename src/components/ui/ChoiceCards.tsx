// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { RadioGroup as Radix } from "radix-ui";
import type { ReactNode } from "react";
import { Icon } from "./Icon";

interface Choice<Value extends string> {
  readonly value: Value;
  /** Starts the card, such as an icon or a crest. */
  readonly picture: ReactNode;
  readonly title: string;
  /** Lines under the title. */
  readonly children?: ReactNode;
  /** One number to compare the cards by. */
  readonly fact?: { readonly name: string; readonly value: string } | undefined;
  /** A detail at the other end of the card. */
  readonly aside?: string;
  /** It says why under the title. */
  readonly isUnavailable?: boolean;
}

interface ChoiceCardsProps<Value extends string> {
  readonly label: string;
  readonly value: Value;
  readonly options: readonly Choice<Value>[];
  readonly onChange: (value: Value) => void;
}

/** One of a few, where each needs more than a word to choose by. */
export function ChoiceCards<Value extends string>({
  label,
  value,
  options,
  onChange,
}: ChoiceCardsProps<Value>) {
  function pick(picked: Value): void {
    if (options.some((option) => option.value === picked && !option.isUnavailable)) {
      onChange(picked);
    }
  }
  return (
    <Radix.Root
      aria-label={label}
      value={value}
      onValueChange={pick}
      className="flex min-w-0 flex-col gap-2"
    >
      {options.map(({ value, picture, title, children, fact, aside, isUnavailable = false }) => (
        <Radix.Item
          key={value}
          value={value}
          aria-disabled={isUnavailable}
          className="relative flex w-full items-start gap-3 border border-control bg-raised px-4 py-3 text-start hover:bg-active aria-disabled:cursor-default aria-disabled:border-dashed aria-disabled:text-muted aria-disabled:hover:bg-raised data-[state=checked]:bg-active"
        >
          {picture}
          <span className="flex min-w-0 grow flex-wrap items-center justify-between gap-x-4">
            <span className="min-w-0 grow basis-32 break-words">
              <span className="block font-semibold text-card">{title}</span>
              {children}
            </span>
            {fact && (
              <span className="text-end">
                <span className="block text-label text-muted">{fact.name}</span> {fact.value}
              </span>
            )}
            {aside !== undefined && <span className="text-end text-muted">{aside}</span>}
          </span>
          <span className="w-5 shrink-0 self-center">
            <Radix.Indicator>
              <Icon name="done" />
              <span className="absolute inset-x-0 bottom-0 h-0.75 bg-link" />
            </Radix.Indicator>
          </span>
        </Radix.Item>
      ))}
    </Radix.Root>
  );
}
