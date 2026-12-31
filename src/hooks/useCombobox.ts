// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { type KeyboardEvent, type ReactNode, useState } from "react";
import { findMatch, type Match } from "../lib/search";

export interface ComboboxOption {
  readonly value: string;
  readonly label: string;
  /** Goes before the label, such as a flag. */
  readonly picture?: ReactNode;
  /** Another name that finds it. */
  readonly alias?: string;
  /** One more thing to choose by, such as a class or a place. */
  readonly fact?: string;
  /** Options of one group must follow each other. */
  readonly group?: string;
  /** Says why it can't be picked. It takes the place of the fact. */
  readonly unavailable?: string;
}

export interface FoundOption extends ComboboxOption {
  readonly match: Match;
}

interface Chosen {
  readonly options: readonly ComboboxOption[];
  readonly value: string | undefined;
  readonly onChange: (value: string) => void;
}

/** What the user typed, what it finds, and which option the arrow keys are on. */
export function useCombobox({ options, value, onChange }: Chosen) {
  const [typed, setTyped] = useState<string>();
  const [isOpen, setOpen] = useState(false);
  const [active, setActive] = useState(-1);

  const found = options.flatMap((option): readonly FoundOption[] => {
    const match = findMatch(option.label, typed ?? "");
    if (match) {
      return [{ ...option, match }];
    }
    const isAlias = findMatch(option.alias ?? "", typed ?? "") !== undefined;
    return isAlias ? [{ ...option, match: [option.label, "", ""] }] : [];
  });
  const chosen = options.findIndex((option) => option.value === value);

  const open = (start: number) => {
    setOpen(true);
    setActive(start);
  };
  const close = () => {
    setOpen(false);
    setTyped(undefined);
  };
  const type = (text: string) => {
    setTyped(text);
    open(0);
  };
  const pick = (option: ComboboxOption | undefined) => {
    if (option && option.unavailable === undefined) {
      onChange(option.value);
      close();
    }
  };
  const move = (distance: 1 | -1) => {
    if (isOpen) {
      // Nothing found leaves it on 0, ready for the next list.
      setActive((active + distance + found.length) % Math.max(1, found.length));
    } else if (chosen >= 0) {
      open(chosen);
    } else {
      open(distance === 1 ? 0 : options.length - 1);
    }
  };
  const pressKey = (event: KeyboardEvent) => {
    const actions: Record<string, () => void> = {
      ArrowDown: () => move(1),
      ArrowUp: () => move(-1),
      ...(isOpen && { Enter: () => pick(found[active]), Escape: close }),
    };
    const action = actions[event.key];
    if (action) {
      event.preventDefault();
      action();
    }
  };

  return {
    text: typed ?? options[chosen]?.label ?? "",
    found,
    isOpen,
    activeValue: isOpen ? found[active]?.value : undefined,
    pick,
    handlers: {
      onClick: () => !isOpen && open(chosen),
      onBlur: close,
      onKeyDown: pressKey,
      onChange: (event: { readonly target: { readonly value: string } }) =>
        type(event.target.value),
    },
  };
}
