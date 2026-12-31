// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import { Icon } from "./Icon";

interface StepsProps {
  readonly label: string;
  readonly names: readonly string[];
  /** The place of the current one, from 0. */
  readonly current: number;
  readonly onReturn: (step: number) => void;
}

/** A task with a fixed order. In a small window only the current step has its name. */
export function Steps({ label, names, current, onReturn }: StepsProps) {
  const { l10n } = useLocalization();
  return (
    <ol aria-label={label} className="flex flex-wrap gap-2">
      {names.map((name, place) => {
        const isDone = place < current;
        const isCurrent = place === current;
        const look = "flex min-h-11 w-full items-center gap-2.5 border-b-3 text-start";
        const words = (
          <>
            <span
              aria-hidden="true"
              className="grid size-6 shrink-0 place-items-center border border-current text-label"
            >
              {isDone ? <Icon name="done" size="small" /> : place + 1}
            </span>
            <span className={isCurrent ? "min-w-0 break-words" : "sr-only md:not-sr-only"}>
              {name}
            </span>
          </>
        );
        return (
          <li
            key={name}
            aria-current={isCurrent ? "step" : undefined}
            className={`grow md:basis-0 ${isCurrent ? "min-w-0 grow-3 md:grow" : "min-w-11 basis-6"}`}
          >
            {isDone ? (
              <button
                type="button"
                aria-label={l10n.getString("steps-done", { step: name })}
                onClick={() => onReturn(place)}
                className={`${look} border-meter font-medium hover:bg-active`}
              >
                {words}
              </button>
            ) : (
              <span
                className={`${look} ${isCurrent ? "border-link font-semibold" : "border-divider font-medium text-muted"}`}
              >
                {words}
              </span>
            )}
          </li>
        );
      })}
    </ol>
  );
}
