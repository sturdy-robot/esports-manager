// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { type ReactLocalization, useLocalization } from "@fluent/react";
import type { Approach, Message } from "../../bindings";
import { useAnswer } from "../../hooks/useInbox";
import { MoveNotice } from "../MoveNotice";
import { Button } from "../ui/Button";

const APPROACHES = [
  "listen",
  "encourage",
  "be-direct",
  "demand-more",
] as const satisfies readonly Approach[];

function nameOf(l10n: ReactLocalization, approach: Approach): string {
  switch (approach) {
    case "listen":
      return l10n.getString("answer-listen");
    case "encourage":
      return l10n.getString("answer-encourage");
    case "be-direct":
      return l10n.getString("answer-be-direct");
    case "demand-more":
      return l10n.getString("answer-demand-more");
  }
}

interface AnswerGroupProps {
  readonly message: Message;
  /** The pages already show what came of it. */
  readonly onAnswered?: () => void;
}

/** The ways to answer a player. None is the right one for everybody. */
export function AnswerGroup({ message: { number }, onAnswered }: AnswerGroupProps) {
  const { l10n } = useLocalization();
  const answering = useAnswer();
  const answer = (approach: Approach) =>
    answering.mutate({ number, approach }, { onSuccess: () => onAnswered?.() });
  const busy = { status: "busy", label: l10n.getString("answer-saving") } as const;
  const last = answering.variables?.approach;
  return (
    <div className="@container flex flex-col gap-3">
      {answering.error && last && (
        <MoveNotice
          title={l10n.getString("answer-not-saved")}
          problem={answering.error}
          onRetry={() => answer(last)}
        />
      )}
      <div className="grid gap-2 @min-[18rem]:grid-cols-2 @min-[44rem]:grid-cols-4">
        {APPROACHES.map((approach) => (
          <Button
            key={approach}
            icon={approach}
            label={nameOf(l10n, approach)}
            // One answer at a time.
            onPress={() => !answering.isPending && answer(approach)}
            state={answering.isPending && approach === last ? busy : { status: "ready" }}
          />
        ))}
      </div>
    </div>
  );
}
