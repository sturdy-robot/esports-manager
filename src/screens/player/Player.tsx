// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import { useState } from "react";
import type { PlayerPage } from "../../bindings";
import { BackLink } from "../../components/ui/BackLink";
import { Button } from "../../components/ui/Button";
import { EmptyState, ErrorState, LoadingState } from "../../components/ui/States";
import { Tabs } from "../../components/ui/Tabs";
import { usePlayerPictures } from "../../hooks/usePictures";
import { usePlayer } from "../../hooks/usePlayer";
import { SQUAD } from "../../lib/address";
import { focusTab } from "../../lib/focus";
import { Head } from "./Head";
import { Matches } from "./Matches";
import { Neighbours } from "./Neighbours";
import { Overview } from "./Overview";
import { Skills } from "./Skills";
import { Talks } from "./Talks";

/** Everything the user knows about one player. */
export function Player({ id }: { readonly id: string }) {
  const { l10n } = useLocalization();
  const player = usePlayer(id);
  const withPictures = usePlayerPictures(id);
  const [part, setPart] = useState("overview");
  const { data } = player;
  return (
    <div className="@container flex min-w-0 flex-col gap-4 break-words">
      <div className="flex flex-wrap justify-between gap-x-4 gap-y-2">
        {data && !data.own ? (
          // Other teams have no page yet, so it leads to where the user was.
          <div className="-ms-4 -my-2">
            <Button
              kind="quiet"
              icon="back"
              label={l10n.getString("new-back")}
              onPress={() => window.history.back()}
            />
          </div>
        ) : (
          <BackLink label={l10n.getString("place-squad")} href={SQUAD} />
        )}
        {data && <Neighbours player={data} withPictures={withPictures} />}
      </div>
      {/* It is here from the start, so its title keeps the focus while the rest loads. */}
      <Head id={id} player={data ?? undefined} withPictures={withPictures} />
      {data && <Parts player={data} part={part} onPartChange={setPart} />}
      {player.isPending && <LoadingState rows={5} />}
      {data === null && (
        <EmptyState
          title={l10n.getString("player-unknown")}
          help={l10n.getString("player-unknown-help")}
        />
      )}
      {player.isError && (
        <ErrorState
          title={l10n.getString("player-failed")}
          help={l10n.getString("player-failed-help")}
          onRetry={() => player.refetch()}
        />
      )}
    </div>
  );
}

interface PartsProps {
  readonly player: PlayerPage;
  readonly part: string;
  readonly onPartChange: (part: string) => void;
}

function Parts({ player, part, onPartChange }: PartsProps) {
  const { l10n } = useLocalization();
  const { own } = player;
  const show = (value: string) => {
    onPartChange(value);
    focusTab(value);
  };
  const parts = [
    {
      value: "overview",
      label: l10n.getString("player-overview"),
      content: <Overview player={player} onOpen={show} />,
    },
    {
      value: "skills",
      label: l10n.getString("player-skills"),
      content: <Skills player={player} />,
    },
    {
      value: "matches",
      label: l10n.getString("place-matches"),
      content: <Matches player={player} />,
    },
    ...(own
      ? [
          {
            value: "talks",
            label: l10n.getString("player-talks"),
            waiting: own.talks.open.length,
            content: <Talks player={player} own={own} />,
          },
        ]
      : []),
  ];
  const shown = parts.find(({ value }) => value === part) ?? parts[0];
  return (
    <Tabs label={player.nickname} tabs={parts} value={shown?.value ?? part} onChange={onPartChange}>
      {shown?.content}
    </Tabs>
  );
}
