// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import { MenuFrame, type MenuFrameProps } from "../../components/MenuFrame";
import { Button } from "../../components/ui/Button";
import { EmptyState, ErrorState } from "../../components/ui/States";
import { useSavedGames } from "../../hooks/useSaves";
import { SavedCareers } from "./SavedCareers";

interface LoadGameProps extends Pick<MenuFrameProps, "theme" | "onThemeSwitch" | "onLeave"> {
  readonly onLoaded: () => void;
  readonly onNewGame: () => void;
}

/** Every career on this computer, and its saves (docs/specs/new-game.md). */
export function LoadGame({ onLoaded, onNewGame, ...look }: LoadGameProps) {
  const { l10n } = useLocalization();
  const games = useSavedGames();
  const title = l10n.getString("menu-load");
  const frame = { ...look, leaveIcon: "back", title } as const;
  if (games.isPending) {
    return null;
  }
  if (!games.data) {
    return (
      <MenuFrame {...frame}>
        <ErrorState
          title={l10n.getString("saves-failed")}
          help={l10n.getString("saves-failed-help")}
          onRetry={() => games.refetch()}
        />
      </MenuFrame>
    );
  }
  if (games.data.careers.length + games.data.unreadable.length === 0) {
    return (
      <MenuFrame {...frame}>
        <div className="flex flex-col items-start gap-3">
          <EmptyState
            title={l10n.getString("saves-none")}
            help={l10n.getString("saves-none-help")}
          />
          <Button kind="main" icon="add" label={l10n.getString("menu-new")} onPress={onNewGame} />
        </div>
      </MenuFrame>
    );
  }
  return <SavedCareers frame={frame} games={games.data} onLoaded={onLoaded} />;
}
