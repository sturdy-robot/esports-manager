// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { type ReactNode, useId } from "react";
import { Icon } from "./Icon";

/** Ties a control to the words around it. Spread it on the control. */
export interface ControlWords {
  readonly id: string;
  readonly "aria-labelledby": string;
  readonly "aria-describedby": string | undefined;
  readonly "aria-invalid": boolean;
}

export interface FieldWords {
  readonly label: string;
  readonly help?: string | undefined;
  /** Replaces the help, and says how to fix the problem. */
  readonly error?: string | undefined;
}

interface FieldProps extends FieldWords {
  readonly children: (words: ControlWords) => ReactNode;
}

/** The label, help and error around a control in a form. */
export function Field({ label, help, error, children }: FieldProps) {
  const id = useId();
  const labelId = `${id}-label`;
  const noteId = `${id}-note`;
  const isInvalid = error !== undefined;
  const hasNote = isInvalid || help !== undefined;
  return (
    <div className="flex min-w-0 flex-col gap-1">
      <label id={labelId} htmlFor={id} className="self-start font-semibold">
        {label}
      </label>
      {children({
        id,
        "aria-labelledby": labelId,
        "aria-describedby": hasNote ? noteId : undefined,
        "aria-invalid": isInvalid,
      })}
      {help !== undefined && !isInvalid && (
        <p id={noteId} className="text-muted">
          {help}
        </p>
      )}
      {/* It is always here, because screen readers only announce changes inside it. */}
      <div aria-live="polite">
        {isInvalid && (
          <p id={noteId} className="flex items-start gap-2 font-semibold text-danger">
            <Icon name="warning" />
            {error}
          </p>
        )}
      </div>
    </div>
  );
}
