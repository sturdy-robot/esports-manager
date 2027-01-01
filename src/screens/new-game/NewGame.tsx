// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import { MenuFrame, type MenuFrameProps } from "../../components/MenuFrame";
import { ErrorState } from "../../components/ui/States";
import { useOffer } from "../../hooks/useOffer";
import { Wizard } from "./Wizard";

interface NewGameProps extends Pick<MenuFrameProps, "theme" | "onThemeSwitch" | "onLeave"> {
  readonly onStarted: () => void;
}

/** Makes a coach and starts a career (docs/specs/new-game.md). */
export function NewGame({ onStarted, ...frame }: NewGameProps) {
  const { l10n } = useLocalization();
  const offer = useOffer();
  if (offer.isPending) {
    return null;
  }
  if (!offer.data) {
    return (
      <MenuFrame
        {...frame}
        leaveIcon="close"
        name={l10n.getString("menu-new")}
        title={l10n.getString("menu-new")}
      >
        <ErrorState
          title={l10n.getString("new-no-world")}
          help={l10n.getString("new-no-world-help")}
          onRetry={() => offer.refetch()}
        />
      </MenuFrame>
    );
  }
  return <Wizard {...frame} offer={offer.data} onStarted={onStarted} />;
}
