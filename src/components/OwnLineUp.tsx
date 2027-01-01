// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import { useSquadPictures } from "../hooks/usePictures";
import { useSquad } from "../hooks/useSquad";
import { SQUAD } from "../lib/address";
import { LineUp } from "./LineUp";
import { Card } from "./ui/Card";
import { Ovr } from "./ui/Ovr";
import { ErrorState, LoadingState } from "./ui/States";

/** The starters of the user's own team, with a link to all its players. */
export function OwnLineUp() {
  const { l10n } = useLocalization();
  const squad = useSquad();
  const withPictures = useSquadPictures();
  const title = l10n.getString("squad-starters");
  if (squad.data) {
    return (
      <LineUp
        title={title}
        players={withPictures(squad.data.starters)}
        ovr={(player) => <Ovr value={player.ovr} />}
        link={{ label: l10n.getString("place-squad"), href: SQUAD }}
      />
    );
  }
  return (
    <Card title={title}>
      {squad.isPending ? (
        <LoadingState rows={5} />
      ) : (
        <ErrorState
          title={l10n.getString("squad-failed")}
          help={l10n.getString("squad-failed-help")}
          onRetry={() => squad.refetch()}
        />
      )}
    </Card>
  );
}
