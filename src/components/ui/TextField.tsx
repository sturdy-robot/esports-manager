// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { Field, type FieldWords } from "./Field";

const LOOK =
  "w-full min-w-0 border border-control bg-base-surface px-3 placeholder:text-muted hover:bg-active aria-invalid:border-danger aria-invalid:inset-ring aria-invalid:inset-ring-danger";

interface TextFieldProps extends FieldWords {
  readonly value: string;
  readonly onChange: (value: string) => void;
  /** Shows the format. It disappears while typing, so rules go in the help. */
  readonly example?: string;
  readonly isLong?: boolean;
}

/** Short or long text. */
export function TextField({ value, onChange, example, isLong = false, ...field }: TextFieldProps) {
  return (
    <Field {...field}>
      {(words) =>
        isLong ? (
          <textarea
            {...words}
            rows={3}
            value={value}
            placeholder={example}
            onChange={(event) => onChange(event.target.value)}
            className={`resize-y py-2 ${LOOK}`}
          />
        ) : (
          <input
            {...words}
            type="text"
            value={value}
            placeholder={example}
            onChange={(event) => onChange(event.target.value)}
            className={`min-h-11 ${LOOK}`}
          />
        )
      }
    </Field>
  );
}
