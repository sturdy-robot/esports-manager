// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { type ReactLocalization, useLocalization } from "@fluent/react";
import { useRef } from "react";
import { Button } from "../../components/ui/Button";
import type { PhotoProblem } from "../../hooks/useOwnPhoto";

interface PhotoFileButtonProps {
  /** Whether the user already has a picture of their own. */
  readonly isAnother: boolean;
  readonly isBusy?: boolean;
  readonly onFile: (file: File) => void;
}

/** Asks the system for a file. The page gets what is in it, and never where it is. */
export function PhotoFileButton({ isAnother, isBusy = false, onFile }: PhotoFileButtonProps) {
  const { l10n } = useLocalization();
  const input = useRef<HTMLInputElement>(null);
  return (
    <>
      <input
        ref={input}
        type="file"
        hidden
        accept="image/png,image/jpeg,image/webp"
        onChange={({ currentTarget }) => {
          const [file] = currentTarget.files ?? [];
          // So choosing the same file again counts as a change.
          currentTarget.value = "";
          if (file) {
            onFile(file);
          }
        }}
      />
      <Button
        icon="install"
        label={isAnother ? l10n.getString("photo-another") : l10n.getString("photo-own")}
        onPress={() => input.current?.click()}
        state={
          isBusy ? { status: "busy", label: l10n.getString("photo-opening") } : { status: "ready" }
        }
      />
    </>
  );
}

/** What is wrong with a file, and what to do about it. */
export function photoProblem(l10n: ReactLocalization, { file, reason }: PhotoProblem): string {
  if (typeof reason === "object") {
    if (reason.heavy) {
      return l10n.getString("photo-heavy", { file, most: reason.heavy.most });
    }
    if (reason.large) {
      return l10n.getString("photo-large", { file, most: reason.large.most });
    }
    return l10n.getString("photo-too-small", { file, least: reason.small.least });
  }
  switch (reason) {
    case "unknown":
      return l10n.getString("photo-unknown", { file });
    case "damaged":
    case "no_such_part":
      return l10n.getString("photo-damaged", { file });
  }
}
