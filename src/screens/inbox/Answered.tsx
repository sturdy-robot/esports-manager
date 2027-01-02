// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import type { Message } from "../../bindings";
import { EndedTalks } from "../../components/inbox/EndedTalks";
import { EmptyState } from "../../components/ui/States";

/** The messages that are over, and what came of each. */
export function Answered({ messages }: { readonly messages: readonly Message[] }) {
  const { l10n } = useLocalization();
  return (
    <div className="bg-raised px-5 py-2">
      {messages.length === 0 ? (
        <EmptyState
          title={l10n.getString("inbox-none-answered")}
          help={l10n.getString("inbox-none-answered-help")}
        />
      ) : (
        <EndedTalks label={l10n.getString("inbox-answered")} messages={messages} />
      )}
    </div>
  );
}
