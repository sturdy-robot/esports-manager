// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import { ErrorState } from "../../components/ui/States";
import { useOffer } from "../../hooks/useOffer";
import { Wizard } from "./Wizard";
import { WizardFrame, type WizardFrameProps } from "./WizardFrame";

interface NewGameProps extends Pick<WizardFrameProps, "theme" | "onThemeSwitch" | "onLeave"> {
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
      <WizardFrame {...frame} title={l10n.getString("menu-new")}>
        <ErrorState
          title={l10n.getString("new-no-world")}
          help={l10n.getString("new-no-world-help")}
          onRetry={() => offer.refetch()}
        />
      </WizardFrame>
    );
  }
  return <Wizard {...frame} offer={offer.data} onStarted={onStarted} />;
}
