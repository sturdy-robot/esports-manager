// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { type ReactLocalization, useLocalization } from "@fluent/react";
import { type FormEvent, useId, useState } from "react";
import type { NotRenamed } from "../../bindings";
import { Button } from "../../components/ui/Button";
import { Question } from "../../components/ui/Question";
import { TextField } from "../../components/ui/TextField";
import { useRenameSave } from "../../hooks/useSaves";
import { type Row, rowName } from "./groups";

interface RenameQuestionProps {
  readonly row: Row;
  readonly longest: number;
  readonly onClose: () => void;
}

/** A name of the user's own keeps an automatic save. */
export function RenameQuestion({ row, longest, onClose }: RenameQuestionProps) {
  const { l10n } = useLocalization();
  const form = useId();
  const [name, setName] = useState(() => rowName(l10n, row));
  const renaming = useRenameSave(onClose);

  function rename(event?: FormEvent): void {
    event?.preventDefault();
    renaming.mutate({ id: row.id, name });
  }

  return (
    <Question
      title={l10n.getString("save-rename-question")}
      help={l10n.getString("save-rename-help")}
      onClose={onClose}
      footer={
        <>
          <Button icon="close" label={l10n.getString("dialog-cancel")} onPress={onClose} />
          <Button
            kind="main"
            icon="done"
            label={l10n.getString("save-rename")}
            onPress={rename}
            state={
              renaming.isPending
                ? { status: "busy", label: l10n.getString("save-renaming") }
                : { status: "ready" }
            }
          />
        </>
      }
    >
      <form id={form} onSubmit={rename}>
        <TextField
          label={l10n.getString("save-name")}
          value={name}
          onChange={setName}
          error={renaming.error ? problemText(l10n, renaming.error, longest) : undefined}
        />
      </form>
    </Question>
  );
}

function problemText(l10n: ReactLocalization, problem: NotRenamed, longest: number): string {
  switch (problem) {
    case "bad_name":
      return l10n.getString("save-bad-name", { most: longest });
    case "full":
      return l10n.getString("save-rename-full");
    default:
      return l10n.getString("save-rename-refused");
  }
}
