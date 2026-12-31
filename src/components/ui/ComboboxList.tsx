// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useEffect } from "react";
import type { FoundOption } from "../../hooks/useCombobox";
import { Icon } from "./Icon";

interface ComboboxListProps {
  readonly id: string;
  readonly labelledBy: string;
  readonly found: readonly FoundOption[];
  readonly chosen: string | undefined;
  /** The option the arrow keys are on. */
  readonly activeId: string | undefined;
  readonly onPick: (option: FoundOption) => void;
}

/** The open list of a `Combobox`. */
export function ComboboxList(props: ComboboxListProps) {
  const { id, labelledBy, found, chosen, activeId, onPick } = props;
  useEffect(() => {
    if (activeId !== undefined) {
      document.getElementById(activeId)?.scrollIntoView({ block: "nearest" });
    }
  }, [activeId]);
  const groups = [...new Set(found.map((option) => option.group))];
  return (
    <div
      id={id}
      role="listbox"
      aria-labelledby={labelledBy}
      className="max-h-80 min-h-0 overflow-y-auto"
    >
      {groups.map((group) => {
        const options = found
          .filter((option) => option.group === group)
          .map((option) => {
            const optionId = `${id}-${option.value}`;
            return (
              <Option
                key={option.value}
                id={optionId}
                option={option}
                isChosen={option.value === chosen}
                isActive={optionId === activeId}
                onPick={() => onPick(option)}
              />
            );
          });
        return group === undefined ? (
          options
        ) : (
          // biome-ignore lint/a11y/useSemanticElements: a fieldset can't be inside a listbox
          <div key={group} role="group" aria-label={group}>
            <p aria-hidden="true" className="px-3 pt-2 text-label text-muted">
              {group}
            </p>
            {options}
          </div>
        );
      })}
    </div>
  );
}

interface OptionProps {
  readonly id: string;
  readonly option: FoundOption;
  readonly isChosen: boolean;
  readonly isActive: boolean;
  readonly onPick: () => void;
}

function Option({ id, option, isChosen, isActive, onPick }: OptionProps) {
  const [before, match, after] = option.match;
  return (
    // The keyboard reaches it through the field.
    <div
      id={id}
      role="option"
      tabIndex={-1}
      aria-selected={isChosen}
      aria-disabled={option.unavailable !== undefined}
      onClick={onPick}
      onKeyDown={undefined}
      className={`flex min-h-11 items-center gap-3 px-3 py-1 hover:bg-active aria-disabled:text-muted aria-selected:font-semibold ${isActive ? "-outline-offset-2 bg-active outline-2 outline-focus" : ""}`}
    >
      <span className="w-5 shrink-0 text-link">{isChosen && <Icon name="done" />}</span>
      {option.picture}
      <span className="min-w-0 break-words">
        {before}
        {match !== "" && (
          <mark className="bg-transparent font-semibold text-link underline underline-offset-3">
            {match}
          </mark>
        )}
        {after}
      </span>{" "}
      <span className="ms-auto min-w-0 text-end text-muted">
        {option.unavailable ?? option.fact}
      </span>
    </div>
  );
}
