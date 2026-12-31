// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { type ReactNode, useId } from "react";
import type { ControlWords } from "./Field";

interface SettingProps {
  readonly name: string;
  readonly help?: string;
  /** One control that applies at once. */
  readonly children: (words: ControlWords) => ReactNode;
}

/** One row in the settings. */
export function Setting({ name, help, children }: SettingProps) {
  const id = useId();
  const nameId = `${id}-name`;
  const helpId = `${id}-help`;
  return (
    <div className="flex flex-wrap items-center justify-between gap-x-6 gap-y-2 py-2">
      <div className="min-w-0">
        <label id={nameId} htmlFor={id} className="font-semibold">
          {name}
        </label>
        {help !== undefined && (
          <p id={helpId} className="text-muted">
            {help}
          </p>
        )}
      </div>
      {children({
        id,
        "aria-labelledby": nameId,
        "aria-describedby": help === undefined ? undefined : helpId,
        "aria-invalid": false,
      })}
    </div>
  );
}
