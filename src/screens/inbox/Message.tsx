// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { Localized, useLocalization } from "@fluent/react";
import { type ReactNode, useEffect } from "react";
import type { Message as MessageData, MessageEnding, Topic } from "../../bindings";
import { AnswerGroup } from "../../components/inbox/AnswerGroup";
import { Known } from "../../components/inbox/Known";
import { ProvokedReply } from "../../components/inbox/ProvokedReply";
import { Button } from "../../components/ui/Button";
import { Icon } from "../../components/ui/Icon";
import { Morale } from "../../components/ui/Morale";
import { PlayerInText } from "../../components/ui/PlayerLink";
import { PlayerPicture } from "../../components/ui/PlayerPicture";
import { useSquadPictures } from "../../hooks/usePictures";
import { messageAddress, open } from "../../lib/address";
import { gameDay } from "../../lib/dates";
import { focusTitle } from "../../lib/focus";

interface MessageProps {
  readonly message: MessageData;
  /** The others that wait for an answer. */
  readonly others: readonly MessageData[];
  /** Without the list beside it, it is the whole page. */
  readonly isPage: boolean;
  /** The address names it, so its title gets the focus. */
  readonly isChosen: boolean;
}

/** One message, and afterwards what came of it. */
export function Message({ message, others, isPage, isChosen }: MessageProps) {
  const { l10n } = useLocalization();
  const [player] = useSquadPictures()([message.player]);
  const { ending, topic, wording, rival } = message;
  const { nickname } = message.player;
  const name = { player: <PlayerInText id={message.player.id} /> };
  const isOver = Boolean(ending);
  // The title changes with the answer.
  // biome-ignore lint/correctness/useExhaustiveDependencies: the new title needs it
  useEffect(() => {
    if (isChosen) {
      focusTitle();
    }
  }, [isOver]);

  const Title = isPage ? "h1" : "h2";
  return (
    <article className="flex min-w-0 flex-col gap-4 bg-raised px-5 py-4 md:px-6">
      <header className="flex flex-wrap items-center gap-x-4 gap-y-2">
        {player && <PlayerPicture id={player.id} picture={player.picture} size="message" />}
        <Title
          tabIndex={-1}
          data-opened={isChosen ? "" : undefined}
          className="min-w-min grow basis-0 break-words font-semibold text-name"
        >
          {ending ? (
            <Localized
              id="message-outcome"
              vars={{ outcome: ending.outcome, player: nickname }}
              elems={name}
            >
              <span />
            </Localized>
          ) : (
            <Localized id="message-wants-to-talk" vars={{ player: nickname }} elems={name}>
              <span />
            </Localized>
          )}
        </Title>
        {ending ? <YourAnswer ending={ending} /> : <LastDay message={message} />}
      </header>
      {ending ? (
        <Answered message={message} ending={ending} others={others} />
      ) : (
        <>
          <Words>{l10n.getString("message-opening", { topic, wording, rival: rival.name })}</Words>
          <Known player={message.player} trust={message.player.trust} />
          <dl className="border-divider border-y py-3">
            <dt className="text-label text-muted">{l10n.getString("player-morale")}</dt>
            <dd className="font-semibold">
              <Morale level={message.player.morale} showWord />
            </dd>
          </dl>
          <AnswerGroup message={message} onAnswered={() => show(message.number)} />
          <p className="text-muted">{l10n.getString("message-unanswered", { player: nickname })}</p>
        </>
      )}
    </article>
  );
}

/** Keeps the message in view once it is no longer the first of the list. */
function show(number: number): void {
  window.location.replace(messageAddress(number));
}

function Words({ children }: { readonly children: ReactNode }) {
  return <p className="break-words text-section">{children}</p>;
}

function LastDay({ message }: { readonly message: MessageData }) {
  const { l10n } = useLocalization();
  return (
    <p
      className={`flex items-center gap-2 font-semibold ${message.is_last_day ? "text-warning" : "text-muted"}`}
    >
      <Icon name="clock" />
      {message.is_last_day
        ? l10n.getString("message-due-today")
        : l10n.getString("message-due-by", { day: gameDay(message.last_day) })}
    </p>
  );
}

function YourAnswer({ ending }: { readonly ending: MessageEnding }) {
  const { l10n } = useLocalization();
  const { approach } = ending;
  return (
    <p className="flex items-center gap-2 text-muted">
      {approach && <Icon name={approach} />}
      {l10n.getString("message-you", { approach: approach ?? "none" })}
    </p>
  );
}

interface AnsweredProps {
  readonly message: MessageData;
  readonly ending: MessageEnding;
  readonly others: readonly MessageData[];
}

/** Whether the user started the talk, below an article. */
const isUpToUser = (topic: Topic) => topic === "provoked" || topic === "hurt-by-rival";

function Answered({ message: { player, topic }, ending, others }: AnsweredProps) {
  const { l10n } = useLocalization();
  const { approach, outcome } = ending;
  const [next] = others;
  return (
    <>
      {approach && (
        <Words>
          {isUpToUser(topic) ? (
            <ProvokedReply
              isHurt={topic === "hurt-by-rival"}
              approach={approach}
              outcome={outcome}
            />
          ) : (
            l10n.getString("message-reply", { approach, outcome })
          )}
        </Words>
      )}
      <Known player={player} />
      <dl className="flex flex-wrap gap-x-8 gap-y-3 border-divider border-y py-3 *:min-w-min *:grow *:basis-0">
        <div>
          <dt className="text-label text-muted">{l10n.getString("player-morale")}</dt>
          <dd className="font-semibold">
            <Morale level={player.morale} showWord />
          </dd>
        </div>
        <div>
          <dt className="text-label text-muted">{l10n.getString("message-trust-title")}</dt>
          <dd className="font-semibold">{l10n.getString("message-trust-change", { outcome })}</dd>
        </div>
      </dl>
      <div className="flex flex-wrap items-center justify-between gap-3">
        <p className="text-muted">{l10n.getString("message-left", { count: others.length })}</p>
        {next && (
          <Button
            kind="card"
            icon="right"
            label={l10n.getString("message-next")}
            onPress={() => open(messageAddress(next.number))}
          />
        )}
      </div>
    </>
  );
}
