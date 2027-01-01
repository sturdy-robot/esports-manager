// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import { useState } from "react";
import type { Inbox as InboxData, Message as MessageData } from "../../bindings";
import { MessageRow } from "../../components/inbox/MessageRow";
import { BackLink } from "../../components/ui/BackLink";
import { PageHeader } from "../../components/ui/PageHeader";
import { EmptyState, ErrorState, LoadingState } from "../../components/ui/States";
import { Tabs } from "../../components/ui/Tabs";
import { useInbox } from "../../hooks/useInbox";
import { useWidthInRem } from "../../hooks/useWidthInRem";
import { INBOX } from "../../lib/address";
import { gameDay } from "../../lib/dates";
import { Answered } from "./Answered";
import { Message } from "./Message";

/** From here on, the open message is beside the list. */
const BOTH_FIT = 48;

interface InboxProps {
  /** The message that the address names, if it names one. */
  readonly number: number | undefined;
}

/** What needs the user's answer, and what came of the answers. */
export function Inbox({ number }: InboxProps) {
  const { l10n } = useLocalization();
  const inbox = useInbox();
  const { element, rem, width } = useWidthInRem();
  const isWide = width >= BOTH_FIT;
  const { open = [], over = [] } = inbox.data ?? {};
  const chosen = [...open, ...over].find((message) => message.number === number);
  const isPage = Boolean(chosen) && !isWide;
  return (
    <div ref={element} className="relative flex min-w-0 flex-col gap-4">
      <span ref={rem} aria-hidden="true" className="invisible absolute w-4" />
      {isPage ? (
        <BackLink label={l10n.getString("place-inbox")} href={INBOX} />
      ) : (
        <PageHeader title={l10n.getString("place-inbox")} />
      )}
      {inbox.data && chosen && isPage && (
        <Message
          key={chosen.number}
          message={chosen}
          others={open.filter((message) => message !== chosen)}
          isPage
          isChosen
        />
      )}
      {inbox.data && !isPage && <Parts inbox={inbox.data} chosen={chosen} isWide={isWide} />}
      {inbox.isPending && <LoadingState rows={3} />}
      {!inbox.data && !inbox.isPending && (
        <ErrorState
          title={l10n.getString("inbox-failed")}
          help={l10n.getString("inbox-failed-help")}
          onRetry={() => inbox.refetch()}
        />
      )}
    </div>
  );
}

interface PartsProps {
  readonly inbox: InboxData;
  readonly chosen: MessageData | undefined;
  readonly isWide: boolean;
}

function Parts({ inbox: { open, over }, chosen, isWide }: PartsProps) {
  const { l10n } = useLocalization();
  const [part, setPart] = useState("open");
  return (
    <Tabs
      label={l10n.getString("place-inbox")}
      value={part}
      onChange={setPart}
      tabs={[
        { value: "open", label: l10n.getString("inbox-open"), waiting: open.length },
        { value: "over", label: l10n.getString("inbox-answered") },
      ]}
    >
      {part === "open" ? (
        <Open messages={open} chosen={chosen} isWide={isWide} />
      ) : (
        <Answered messages={over} />
      )}
    </Tabs>
  );
}

interface OpenProps {
  readonly messages: readonly MessageData[];
  readonly chosen: MessageData | undefined;
  readonly isWide: boolean;
}

function Open({ messages, chosen, isWide }: OpenProps) {
  const { l10n } = useLocalization();
  const shown = isWide ? (chosen ?? messages[0]) : undefined;
  if (messages.length === 0 && !shown) {
    return (
      <div className="bg-raised px-5 py-2">
        <EmptyState title={l10n.getString("inbox-none")} help={l10n.getString("inbox-none-help")} />
      </div>
    );
  }
  return (
    <div
      className={
        isWide && messages.length > 0
          ? "grid items-start gap-4 grid-cols-[minmax(0,1fr)_minmax(0,2fr)]"
          : ""
      }
    >
      {messages.length > 0 && <List messages={messages} shown={shown} />}
      {shown && (
        <Message
          key={shown.number}
          message={shown}
          others={messages.filter((message) => message !== shown)}
          isPage={false}
          isChosen={shown === chosen}
        />
      )}
    </div>
  );
}

interface ListProps {
  readonly messages: readonly MessageData[];
  readonly shown: MessageData | undefined;
}

/** Grouped by the last day to answer. Rust sends the soonest first. */
function List({ messages, shown }: ListProps) {
  const { l10n } = useLocalization();
  const days = [...new Set(messages.map(({ last_day }) => last_day))];
  return (
    <div className="min-w-0 bg-raised">
      {days.map((day) => {
        const group = messages.filter(({ last_day }) => last_day === day);
        const title = group[0]?.is_last_day
          ? l10n.getString("message-due-today")
          : l10n.getString("message-due-by", { day: gameDay(day) });
        return (
          <section
            key={day}
            aria-label={title}
            className="border-divider border-t first:border-t-0"
          >
            <h2 className="px-4 pt-3 pb-2 text-label text-muted">{title}</h2>
            <ul>
              {group.map((message) => (
                <li key={message.number} className="border-divider border-t">
                  <MessageRow message={message} isOpen={message === shown} />
                </li>
              ))}
            </ul>
          </section>
        );
      })}
    </div>
  );
}
