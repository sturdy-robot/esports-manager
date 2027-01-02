// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import type { MatchToday } from "../../bindings";
import { LineUp } from "../../components/LineUp";
import { matchRoundText } from "../../components/league/roundText";
import { MoveNotice } from "../../components/MoveNotice";
import { OwnLineUp } from "../../components/OwnLineUp";
import { TeamForm } from "../../components/TeamForm";
import { Button } from "../../components/ui/Button";
import { useRivalPictures } from "../../hooks/usePictures";
import { usePlayMatch } from "../../hooks/useTime";
import { MatchFrame, type MatchTheme } from "./MatchFrame";

interface BeforeMatchProps extends MatchTheme {
  readonly today: MatchToday;
  /** From now on, the user waits for the result of this match. */
  readonly onPlay: () => void;
}

/** Who plays today, and what the user knows about the other team. */
export function BeforeMatch({ today: { game, rivals }, onPlay, ...theme }: BeforeMatchProps) {
  const { l10n } = useLocalization();
  const play = usePlayMatch();
  const withPictures = useRivalPictures();
  return (
    <MatchFrame
      {...theme}
      match={game}
      canLeave
      title={l10n.getString("match-today-at", { hour: game.hour })}
      detail={l10n.getString("match-round-of", {
        round: matchRoundText(l10n, game.round),
        part: l10n.getString("match-best-of", { games: game.best_of }),
      })}
      about={(side) => <TeamForm side={side} />}
      footer={
        <>
          <p className="me-auto text-muted max-md:hidden">{l10n.getString("match-leave-help")}</p>
          <Button
            kind="main"
            icon="resume"
            label={l10n.getString("match-play")}
            state={
              play.isPending
                ? { status: "busy", label: l10n.getString("match-playing") }
                : { status: "ready" }
            }
            onPress={() => {
              onPlay();
              play.mutate();
            }}
          />
        </>
      }
    >
      {play.error && (
        <MoveNotice
          title={l10n.getString("career-not-moved")}
          problem={play.error}
          onRetry={() => play.mutate()}
        />
      )}
      <div className="grid min-w-0 items-start gap-4 @4xl:grid-cols-2">
        <OwnLineUp />
        <LineUp
          title={l10n.getString("match-rivals", { team: game.them.team.name })}
          players={withPictures(rivals)}
          ovr={({ ovr }) => l10n.getString("ovr-range", { least: ovr.least, most: ovr.most })}
        />
      </div>
    </MatchFrame>
  );
}
