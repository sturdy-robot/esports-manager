// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { type ReactLocalization, useLocalization } from "@fluent/react";
import { Button } from "../../components/ui/Button";
import { Icon } from "../../components/ui/Icon";
import { Question } from "../../components/ui/Question";
import { useDeleteSaves } from "../../hooks/useSaves";
import { gameDay } from "../../lib/dates";
import { type Group, type Row, rowName } from "./groups";

interface DeleteQuestionProps {
  readonly group: Group;
  /** Exactly what goes. */
  readonly rows: readonly Row[];
  readonly isCareer?: boolean;
  readonly onClose: () => void;
}

/** Nothing brings a save back, so the question names what goes. */
export function DeleteQuestion({ group, rows, isCareer = false, onClose }: DeleteQuestionProps) {
  const { l10n } = useLocalization();
  const deleting = useDeleteSaves();
  const { title, help } = isCareer ? careerWords(l10n, group) : saveWords(l10n, group, rows[0]);
  return (
    <Question
      isWarning
      title={title}
      help={help}
      onClose={onClose}
      footer={
        <>
          <Button icon="close" label={l10n.getString("save-keep")} onPress={onClose} />
          <Button
            kind="destroy"
            icon="delete"
            label={
              isCareer
                ? l10n.getString("save-delete-all", { count: rows.length })
                : l10n.getString("save-delete")
            }
            onPress={() =>
              deleting.mutate(
                rows.map(({ id }) => id),
                { onSuccess: onClose },
              )
            }
            state={
              deleting.isPending
                ? { status: "busy", label: l10n.getString("save-deleting") }
                : { status: "ready" }
            }
          />
        </>
      }
    >
      {deleting.isError && (
        <p role="alert" className="flex items-start gap-2 font-semibold text-danger">
          <Icon name="warning" />
          {l10n.getString("save-not-deleted")}
        </p>
      )}
    </Question>
  );
}

interface Words {
  readonly title: string;
  readonly help: string;
}

function careerWords(l10n: ReactLocalization, { career }: Group): Words {
  const days = career?.saves.map(({ today }) => today).sort() ?? [];
  const [first = "", last = first] = [days[0], days.at(-1)];
  return {
    title: l10n.getString("save-delete-career-question", {
      coach: career?.coach ?? "",
      team: career?.team.name ?? "",
    }),
    help: l10n.getString("save-delete-career-help", {
      count: days.length,
      first: gameDay(first),
      last: gameDay(last),
    }),
  };
}

function saveWords(l10n: ReactLocalization, group: Group, row: Row | undefined): Words {
  const title = l10n.getString("save-delete-question", { name: row ? rowName(l10n, row) : "" });
  if (!row?.save) {
    return { title, help: l10n.getString("save-delete-unreadable") };
  }
  return {
    title,
    help: l10n.getString("save-delete-help", {
      day: gameDay(row.save.today),
      others: group.rows.length - 1,
    }),
  };
}
