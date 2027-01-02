// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import type { Approach, Message } from "../../bindings";
import { useAnswer } from "../../hooks/useInbox";
import { MoveNotice } from "../MoveNotice";
import { Approaches } from "./Approaches";

interface AnswerGroupProps {
  readonly message: Message;
  /** The pages already show what came of it. */
  readonly onAnswered?: () => void;
}

/** The ways to answer a player who wants to talk. */
export function AnswerGroup({ message: { number }, onAnswered }: AnswerGroupProps) {
  const { l10n } = useLocalization();
  const answering = useAnswer();
  const answer = (approach: Approach) =>
    answering.mutate({ number, approach }, { onSuccess: () => onAnswered?.() });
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
      <Approaches onChoose={answer} saving={answering.isPending ? last : undefined} />
    </div>
  );
}
