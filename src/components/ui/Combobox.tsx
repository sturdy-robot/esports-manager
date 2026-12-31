// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import { Popover } from "radix-ui";
import { type ComboboxOption, useCombobox } from "../../hooks/useCombobox";
import { ComboboxList } from "./ComboboxList";
import { Field, type FieldWords } from "./Field";
import { Icon } from "./Icon";

interface ComboboxProps extends FieldWords {
  readonly value: string | undefined;
  readonly options: readonly ComboboxOption[];
  readonly onChange: (value: string) => void;
  readonly example: string;
  /** Such as "3 champions". */
  readonly count: (found: number) => string;
  /** Such as "No champion called “xyz”". */
  readonly none: (typed: string) => string;
}

/** One from a long list, found by typing part of its name. */
export function Combobox(props: ComboboxProps) {
  const { label, help, error, value, options, example, count, none } = props;
  const { l10n } = useLocalization();
  const { text, found, isOpen, activeValue, pick, handlers } = useCombobox(props);
  // While the user types, the picture of the last choice would be wrong.
  const picture = options.find((one) => one.value === value && one.label === text)?.picture;
  const hasFound = found.length > 0;
  const notes = hasFound ? [count(found.length)] : [none(text), l10n.getString("search-none-help")];
  return (
    <Field label={label} help={help} error={error}>
      {(words) => {
        const listId = `${words.id}-list`;
        const activeId = activeValue === undefined ? undefined : `${listId}-${activeValue}`;
        return (
          <Popover.Root open={isOpen}>
            <Popover.Anchor className="relative flex items-center">
              <span className="pointer-events-none absolute start-3 text-muted">
                {picture ?? <Icon name="talent" />}
              </span>
              <input
                {...words}
                {...handlers}
                type="text"
                role="combobox"
                autoComplete="off"
                aria-autocomplete="list"
                aria-expanded={isOpen && hasFound}
                aria-controls={isOpen && hasFound ? listId : undefined}
                aria-activedescendant={activeId}
                placeholder={example}
                value={text}
                className={`min-h-11 w-full min-w-0 text-ellipsis border border-control bg-base-surface pe-10 placeholder:text-muted hover:bg-active aria-invalid:border-danger aria-invalid:inset-ring aria-invalid:inset-ring-danger ${picture ? "ps-12" : "ps-10"}`}
              />
              <span className="pointer-events-none absolute end-3">
                <Icon name={isOpen ? "collapse" : "expand"} />
              </span>
            </Popover.Anchor>
            {/* Always here, because screen readers only announce changes inside it. */}
            <p role="status" className="sr-only">
              {isOpen && notes.map((note) => <span key={note}>{note} </span>)}
            </p>
            {/* No portal: it stays in the page beside its field, also inside a dialog. */}
            <Popover.Content
              role="presentation"
              sideOffset={4}
              collisionPadding={8}
              onOpenAutoFocus={(event) => event.preventDefault()}
              onCloseAutoFocus={(event) => event.preventDefault()}
              // The field keeps the focus, or it would close before the click arrives.
              onMouseDown={(event) => event.preventDefault()}
              className="z-10 flex max-h-(--radix-popover-content-available-height) w-(--radix-popover-trigger-width) flex-col border border-control bg-raised text-primary"
            >
              {hasFound && (
                <ComboboxList
                  id={listId}
                  labelledBy={words["aria-labelledby"]}
                  found={found}
                  chosen={value}
                  activeId={activeId}
                  onPick={pick}
                />
              )}
              <div aria-hidden="true" className="px-3 py-2 text-muted">
                {notes.map((note) => (
                  <p
                    key={note}
                    className="first:not-last:font-semibold first:not-last:text-primary"
                  >
                    {note}
                  </p>
                ))}
              </div>
            </Popover.Content>
          </Popover.Root>
        );
      }}
    </Field>
  );
}
