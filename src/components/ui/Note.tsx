// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { Icon } from "./Icon";

interface NoteProps {
  readonly kind: "done" | "error";
  /** What happened, as a whole sentence or two. */
  readonly text: string;
}

/**
 * How something that the user asked for went. It stays until the next one. Put
 * it in an element with `aria-live` that is always there.
 */
export function Note({ kind, text }: NoteProps) {
  const isError = kind === "error";
  return (
    <div
      className={`flex items-start gap-3 border px-4 py-3 ${isError ? "border-danger text-danger" : "border-control"}`}
    >
      <Icon name={isError ? "warning" : "done"} />
      <p className="min-w-0 break-words">{text}</p>
    </div>
  );
}
