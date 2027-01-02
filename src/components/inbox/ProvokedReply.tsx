// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import type { Approach, Outcome } from "../../bindings";

interface ProvokedReplyProps {
  /** Whether the provocation hurt them. The others don't need comforting. */
  readonly isHurt: boolean;
  readonly approach: Approach;
  readonly outcome: Outcome;
}

/** What a player says after the user talked to them about a provocation. */
export function ProvokedReply({ isHurt, approach, outcome }: ProvokedReplyProps) {
  const { l10n } = useLocalization();
  return isHurt
    ? l10n.getString("hurt-reply", { approach, outcome })
    : l10n.getString("provoked-reply", { approach, outcome });
}
