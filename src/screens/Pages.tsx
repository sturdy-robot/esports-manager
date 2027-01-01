// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import type { ReactNode } from "react";
import type { Settings as UserSettings } from "../bindings";
import { CareerShell } from "../components/CareerShell";
import { Button } from "../components/ui/Button";
import { ErrorState } from "../components/ui/States";
import { useAddress } from "../hooks/useAddress";
import { useCareer } from "../hooks/useCareer";
import { useTitleFocus } from "../hooks/useTitleFocus";
import type { Theme } from "../lib/theme";
import { LoadGame } from "./load-game/LoadGame";
import { MainMenu } from "./MainMenu";
import { NewGame } from "./new-game/NewGame";
import { Settings, type SettingsInUse } from "./Settings";
import { Squad } from "./Squad";

interface PagesProps {
  readonly settings: SettingsInUse;
  readonly onSettingsChange: (change: Partial<UserSettings>) => void;
  readonly theme: Theme;
  readonly onThemeSwitch: () => void;
  /** Something that the user must know, at the top of any page. */
  readonly notice: ReactNode;
}

function open(address: string): void {
  window.location.hash = address;
}

/** The page that the address names. An unknown one is the main menu. */
export function Pages({ settings, onSettingsChange, theme, onThemeSwitch, notice }: PagesProps) {
  const { l10n } = useLocalization();
  const address = useAddress();
  const career = useCareer();
  useTitleFocus(address);

  // Rust answers at once, so waiting shows nothing instead of a menu that changes.
  if (career.isPending) {
    return null;
  }
  const frame = { theme, onThemeSwitch, onLeave: () => open("") };
  const play = () => open("/squad");
  if (address === "#/new") {
    return <NewGame {...frame} onStarted={play} />;
  }
  if (address === "#/load") {
    return <LoadGame {...frame} onLoaded={play} onNewGame={() => open("/new")} />;
  }
  const isSettings = address === "#/settings";
  if (!isSettings && !(address === "#/squad" && career.data)) {
    return (
      <MainMenu
        notice={
          <>
            {notice}
            {career.isError && (
              <ErrorState
                title={l10n.getString("career-failed")}
                help={l10n.getString("career-failed-help")}
                onRetry={() => career.refetch()}
              />
            )}
          </>
        }
        hasCareer={Boolean(career.data)}
        onResume={play}
        onNewGame={() => open("/new")}
        onLoadGame={() => open("/load")}
        onOpenSettings={() => open("/settings")}
      />
    );
  }
  const leave = (
    <Button label={l10n.getString("settings-leave")} icon="quit" onPress={() => open("")} />
  );
  const page = (
    <>
      {notice}
      {isSettings ? (
        <Settings settings={settings} onChange={onSettingsChange} leave={leave} />
      ) : (
        <Squad />
      )}
    </>
  );
  if (!career.data) {
    return <main className="mx-auto flex max-w-3xl flex-col gap-4 p-6">{page}</main>;
  }
  return (
    <CareerShell career={career.data} address={address} theme={theme} onThemeSwitch={onThemeSwitch}>
      {page}
    </CareerShell>
  );
}
