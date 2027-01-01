// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { Icon } from "./Icon";

interface NoteProps {
  readonly kind: "done" | "error";
  /** What happened, as a whole sentence or two. */
  readonly text: string;
  /** What went wrong, in English, for a bug report. */
  readonly detail?: string;
}

/**
 * How something that the user asked for went. It stays until the next one. Put
 * it in an element with `aria-live` that is always there.
 */
export function Note({ kind, text, detail }: NoteProps) {
  const isError = kind === "error";
  return (
    <div
      className={`flex items-start gap-3 border px-4 py-3 ${isError ? "border-danger text-danger" : "border-control"}`}
    >
      <Icon name={isError ? "warning" : "done"} />
      <div className="min-w-0 break-words">
        <p>{text}</p>
        {detail && (
          <p lang="en" className="select-text text-muted">
            {detail}
          </p>
        )}
      </div>
    </div>
  );
}
