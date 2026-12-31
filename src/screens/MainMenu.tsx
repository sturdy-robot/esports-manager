// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { Localized, useLocalization } from "@fluent/react";
import type { ReactNode } from "react";
import logo from "../assets/logo.svg";
import { OutsideLinks } from "../components/OutsideLinks";
import { Button } from "../components/ui/Button";
import { useAbout } from "../hooks/useAbout";
import { useCanQuit } from "../hooks/useCanQuit";
import { quit } from "../lib/quit";

interface MainMenuProps {
  readonly notice: ReactNode;
  readonly hasCareer: boolean;
  readonly onResume: () => void;
  readonly onNewGame: () => void;
  readonly onOpenSettings: () => void;
}

/** The first page of the game. */
export function MainMenu({
  notice,
  hasCareer,
  onResume,
  onNewGame,
  onOpenSettings,
}: MainMenuProps) {
  const { l10n } = useLocalization();
  const canQuit = useCanQuit();
  const soon = { status: "unavailable", reason: l10n.getString("menu-soon") } as const;
  const noSaves = { status: "unavailable", reason: l10n.getString("menu-no-saves") } as const;
  return (
    <div className="flex min-h-window flex-col">
      <main className="flex flex-1 flex-col items-center justify-center gap-7 px-6 pt-4 pb-2">
        {notice}
        <h1 tabIndex={-1}>
          <img src={logo} alt={l10n.getString("app-title")} className="w-115 max-w-full" />
        </h1>
        <nav
          aria-label={l10n.getString("settings-leave")}
          className="flex w-full max-w-80 flex-col gap-2.5"
        >
          {hasCareer && (
            <Button
              isWide
              kind="main"
              icon="resume"
              label={l10n.getString("menu-resume")}
              onPress={onResume}
            />
          )}
          <Button isWide icon="add" label={l10n.getString("menu-new")} onPress={onNewGame} />
          <Button isWide icon="saves" label={l10n.getString("menu-load")} state={noSaves} />
          <Button isWide icon="edit" label={l10n.getString("menu-editor")} state={soon} />
          <Button
            isWide
            icon="settings"
            label={l10n.getString("place-settings")}
            onPress={onOpenSettings}
          />
          {canQuit && (
            <Button isWide icon="quit" label={l10n.getString("menu-quit")} onPress={quit} />
          )}
        </nav>
      </main>
      <footer className="flex flex-wrap items-center justify-between gap-x-4 gap-y-2 p-2 pe-4">
        <OutsideLinks />
        <Version />
      </footer>
    </div>
  );
}

function Version() {
  const about = useAbout();
  if (about.isPending) {
    return null;
  }
  if (about.isError) {
    return (
      <Localized id="app-failed">
        <p role="alert" />
      </Localized>
    );
  }
  return (
    <Localized id="app-version" vars={{ version: about.data.version }}>
      <p className="text-muted" />
    </Localized>
  );
}
