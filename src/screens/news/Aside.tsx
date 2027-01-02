// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { Localized, useLocalization } from "@fluent/react";
import { type ReactNode, useEffect, useRef, useState } from "react";
import type {
  ArticleAside,
  ArticlePlayer,
  NextMeeting,
  Stand,
  TalkAbout,
  TalkerAside,
  TargetAside,
} from "../../bindings";
import { Approaches } from "../../components/inbox/Approaches";
import { ProvokedReply } from "../../components/inbox/ProvokedReply";
import { MoveNotice } from "../../components/MoveNotice";
import { Button } from "../../components/ui/Button";
import { Card } from "../../components/ui/Card";
import { Icon } from "../../components/ui/Icon";
import { PlayerInText } from "../../components/ui/PlayerLink";
import { PlayerPicture } from "../../components/ui/PlayerPicture";
import { useStand, useTalkAbout } from "../../hooks/useNews";
import { useArticlePictures } from "../../hooks/usePictures";
import { gameDay } from "../../lib/dates";

interface OfArticle {
  /** The number of the article. */
  readonly number: number;
}

/** What an article means for the user's team, until its next match. */
export function Aside({ number, aside }: OfArticle & { readonly aside: ArticleAside }) {
  return aside.target ? (
    <Target number={number} target={aside.target} />
  ) : (
    <Talker number={number} talker={aside.talker} />
  );
}

/** The day of the match ahead, if there is one. */
const dayOf = (next: NextMeeting) => (typeof next === "object" ? gameDay(next.on) : undefined);

const splitOf = (next: NextMeeting) => (next === "not_this_split" ? "over" : "on");

function Target({ number, target }: OfArticle & { readonly target: TargetAside }) {
  const { l10n } = useLocalization();
  const { player, rival, reaction, wording, talk, next } = target;
  const day = dayOf(next);
  const split = splitOf(next);
  if (!player) {
    return (
      <Card title={l10n.getString("provoked-team-read")}>
        <p>
          {day
            ? l10n.getString("provoked-team", { day })
            : l10n.getString("provoked-team-after-defeat", { split })}
        </p>
      </Card>
    );
  }
  return (
    <Card
      title={
        <Localized
          id="provoked-read"
          vars={{ player: player.nickname }}
          elems={{ player: <PlayerInText id={player.id} /> }}
        >
          <span />
        </Localized>
      }
    >
      <Says number={number} player={player}>
        <blockquote>
          {day
            ? l10n.getString("provoked-line", { reaction, wording, rival })
            : l10n.getString("provoked-line-after-defeat", { reaction, wording, rival })}
        </blockquote>
        <p className="text-label text-muted">
          {day
            ? l10n.getString("provoked-reaction", { reaction, day })
            : l10n.getString("provoked-reaction-after-defeat", { reaction, split })}
        </p>
      </Says>
      <Talk number={number} player={player} talk={talk} isHurt={reaction === "hurt"} />
    </Card>
  );
}

interface SaysProps extends OfArticle {
  readonly player: ArticlePlayer;
  readonly children: ReactNode;
}

/** A player's picture beside their words. */
function Says({ number, player, children }: SaysProps) {
  const [pictured] = useArticlePictures(number)([player]);
  return (
    <div className="flex items-start gap-3">
      <PlayerPicture id={player.id} picture={pictured?.picture} size="list" />
      <div className="min-w-0 break-words">{children}</div>
    </div>
  );
}

interface TalkProps extends OfArticle {
  readonly player: ArticlePlayer;
  readonly talk: TalkAbout;
  readonly isHurt: boolean;
}

function Talk({ number, player: { id, nickname }, talk, isHurt }: TalkProps) {
  const { l10n } = useLocalization();
  const talking = useTalkAbout(number);
  const [isOpen, setOpen] = useState(false);
  if (typeof talk === "object") {
    const { approach, outcome } = talk.over;
    return (
      <div className="flex flex-col gap-1 border-divider border-t pt-3">
        <Told key="result" isNew={!talking.isIdle}>
          <Icon name={approach} />
          {l10n.getString("message-you", { approach })}
        </Told>
        <blockquote className="break-words">
          <ProvokedReply isHurt={isHurt} approach={approach} outcome={outcome} />
        </blockquote>
        <Localized
          id="message-outcome"
          vars={{ outcome, player: nickname }}
          elems={{ player: <PlayerInText id={id} /> }}
        >
          <p className="text-label text-muted" />
        </Localized>
      </div>
    );
  }
  if (!isOpen) {
    return (
      <div>
        <Button
          icon="talk"
          label={l10n.getString("provoked-talk", { player: nickname })}
          onPress={() => setOpen(true)}
          state={
            talk === "none_left"
              ? { status: "unavailable", reason: l10n.getString("provoked-none-left") }
              : { status: "ready" }
          }
        />
      </div>
    );
  }
  const last = talking.variables;
  return (
    <div className="@container flex flex-col gap-3 border-divider border-t pt-3">
      <Told key="question" isNew>
        {l10n.getString("provoked-how", { player: nickname })}
      </Told>
      {talking.error && last && (
        <MoveNotice
          title={l10n.getString("answer-not-saved")}
          problem={talking.error}
          onRetry={() => talking.mutate(last)}
        />
      )}
      <Approaches
        onChoose={(approach) => talking.mutate(approach)}
        saving={talking.isPending ? last : undefined}
      />
    </div>
  );
}

interface ToldProps {
  /** It replaces the button that the user just pressed, so it takes the focus. */
  readonly isNew: boolean;
  readonly children: ReactNode;
}

function Told({ isNew, children }: ToldProps) {
  const ref = useRef<HTMLParagraphElement>(null);
  const wasNew = useRef(isNew);
  useEffect(() => {
    if (wasNew.current) {
      ref.current?.focus();
    }
  }, []);
  return (
    <p
      ref={ref}
      tabIndex={-1}
      className="flex min-w-0 items-center gap-2 break-words font-semibold"
    >
      {children}
    </p>
  );
}

function Talker({ number, talker }: OfArticle & { readonly talker: TalkerAside }) {
  const { l10n } = useLocalization();
  const standing = useStand(number);
  const { player, rivals, wording, stand, quiet_days: days, next } = talker;
  const day = dayOf(next);
  const { nickname } = player;
  const last = standing.variables;
  const busy = { status: "busy", label: l10n.getString("answer-saving") } as const;
  const button = (one: Stand, label: string) => (
    <Button
      icon={one === "back" ? "encourage" : "down"}
      label={label}
      onPress={() => !standing.isPending && standing.mutate(one)}
      state={standing.isPending && one === last ? busy : { status: "ready" }}
    />
  );
  return (
    <Card
      title={
        <Localized
          id="provoker-title"
          vars={{ player: nickname, team: rivals.name }}
          elems={{ player: <PlayerInText id={player.id} /> }}
        >
          <span />
        </Localized>
      }
    >
      {talker.will_want_revenge && (
        <p>
          {day
            ? l10n.getString("provoker-revenge", { team: rivals.name, day })
            : l10n.getString("provoker-revenge-after-win", {
                team: rivals.name,
                split: splitOf(next),
              })}
        </p>
      )}
      {stand ? (
        <Says number={number} player={player}>
          <Told isNew={!standing.isIdle}>
            {l10n.getString("provoker-told", { stand, player: nickname })}
          </Told>
          <blockquote>
            {stand === "back" && !day
              ? l10n.getString("provoker-backed-after-win", { wording })
              : l10n.getString("provoker-reply", { stand, wording })}
          </blockquote>
        </Says>
      ) : (
        <>
          {standing.error && last && (
            <MoveNotice
              title={l10n.getString("answer-not-saved")}
              problem={standing.error}
              onRetry={() => standing.mutate(last)}
            />
          )}
          <div className="flex flex-wrap gap-2">
            {button("back", l10n.getString("provoker-back", { player: nickname }))}
            {button("tone-down", l10n.getString("provoker-tone-down"))}
          </div>
          <p className="text-label text-muted">
            {l10n.getString("provoker-quiet", { player: nickname, days })}
          </p>
        </>
      )}
    </Card>
  );
}
