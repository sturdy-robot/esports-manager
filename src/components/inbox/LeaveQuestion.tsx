// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import type { Message } from "../../bindings";
import { useSquadPictures } from "../../hooks/usePictures";
import { Button } from "../ui/Button";
import { PlayerPicture } from "../ui/PlayerPicture";
import { Question } from "../ui/Question";

interface LeaveQuestionProps {
  /** The messages on their last day. */
  readonly messages: readonly Message[];
  /** Time moves, and each message has its effect. */
  readonly onLeave: () => void;
  readonly onAnswer: () => void;
  readonly onClose: () => void;
}

/** Nobody can answer a message after its last day, so the game asks once. */
export function LeaveQuestion({ messages, onLeave, onAnswer, onClose }: LeaveQuestionProps) {
  const { l10n } = useLocalization();
  const withPictures = useSquadPictures();
  const count = messages.length;
  return (
    <Question
      isWarning
      title={l10n.getString("leave-question", { count })}
      help={l10n.getString("leave-help")}
      onClose={onClose}
      footer={
        <>
          <Button
            kind="card"
            icon="talk"
            label={l10n.getString("leave-answer", { count })}
            onPress={onAnswer}
          />
          <Button icon="continue" label={l10n.getString("career-continue")} onPress={onLeave} />
        </>
      }
    >
      <ul className="flex flex-col gap-3">
        {withPictures(messages.map(({ player }) => player)).map(({ id, picture, nickname }) => (
          <li key={id} className="flex items-center gap-3">
            <PlayerPicture id={id} picture={picture} size="list" />
            <span className="min-w-0 break-words">
              {l10n.getString("leave-effect", { player: nickname })}
            </span>
          </li>
        ))}
      </ul>
    </Question>
  );
}
