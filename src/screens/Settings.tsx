// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import type { ReactNode } from "react";
import { LanguageSetting } from "../components/LanguageSetting";
import { OvrLookSetting } from "../components/OvrLookSetting";
import { ThemeSetting } from "../components/ThemeSetting";
import { Card } from "../components/ui/Card";
import type { OvrLook } from "../components/ui/Ovr";
import { PageHeader } from "../components/ui/PageHeader";
import type { ThemeChoice } from "../lib/theme";

export interface SettingsInUse {
  readonly language: string;
  readonly setLanguage: (tag: string) => void;
  readonly themeChoice: ThemeChoice;
  readonly chooseTheme: (choice: ThemeChoice) => void;
  readonly ovrLook: OvrLook;
  readonly setOvrLook: (look: OvrLook) => void;
}

interface SettingsProps {
  readonly settings: SettingsInUse;
  /** The way out, which depends on where the user came from. */
  readonly leave: ReactNode;
}

/** How the user fits the game to themselves (docs/specs/settings.md). */
export function Settings({ settings, leave }: SettingsProps) {
  const { l10n } = useLocalization();
  return (
    <>
      <PageHeader title={l10n.getString("place-settings")}>{leave}</PageHeader>
      <div className="max-w-3xl">
        <Card title={l10n.getString("settings-display")}>
          <div className="flex flex-col divide-y divide-divider">
            <LanguageSetting language={settings.language} onChange={settings.setLanguage} />
            <ThemeSetting choice={settings.themeChoice} onChange={settings.chooseTheme} />
            <OvrLookSetting look={settings.ovrLook} onChange={settings.setOvrLook} />
          </div>
        </Card>
      </div>
    </>
  );
}
