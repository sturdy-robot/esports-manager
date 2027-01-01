// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { type ReactLocalization, useLocalization } from "@fluent/react";
import type { NotMoved } from "../bindings";
import { focusTitle } from "../lib/focus";
import { Banner } from "./ui/Banner";

interface MoveNoticeProps {
  /** What didn't happen. */
  readonly title: string;
  readonly problem: NotMoved;
  readonly onRetry: () => void;
}

function helpFor(l10n: ReactLocalization, problem: NotMoved): string {
  switch (problem) {
    case "full":
      return l10n.getString("settings-disk-full");
    case "refused":
      return l10n.getString("settings-refused");
    default:
      return l10n.getString("career-damaged", { detail: problem.damaged.detail });
  }
}

/** Why the save didn't change. Everything before it is safe. */
export function MoveNotice({ title, problem, onRetry }: MoveNoticeProps) {
  const { l10n } = useLocalization();
  return (
    <Banner
      kind="error"
      title={title}
      help={helpFor(l10n, problem)}
      action={{
        label: l10n.getString("state-retry"),
        icon: "retry",
        // The button goes away with the message, so the focus needs another place.
        onPress: () => {
          onRetry();
          focusTitle();
        },
      }}
    />
  );
}
