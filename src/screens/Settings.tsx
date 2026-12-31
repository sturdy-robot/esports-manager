// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import type { ReactNode } from "react";
import type { Settings as UserSettings } from "../bindings";
import { LanguageSetting } from "../components/LanguageSetting";
import { OvrLookSetting } from "../components/OvrLookSetting";
import { ThemeSetting } from "../components/ThemeSetting";
import { Card } from "../components/ui/Card";
import { PageHeader } from "../components/ui/PageHeader";

/** The user's settings, with a language even when the user chose none. */
export interface SettingsInUse extends UserSettings {
  readonly language: string;
}

interface SettingsProps {
  readonly settings: SettingsInUse;
  readonly onChange: (change: Partial<UserSettings>) => void;
  /** The way out, which depends on where the user came from. */
  readonly leave: ReactNode;
}

/** How the user fits the game to themselves (docs/specs/settings.md). */
export function Settings({ settings, onChange, leave }: SettingsProps) {
  const { l10n } = useLocalization();
  return (
    <>
      <PageHeader title={l10n.getString("place-settings")}>{leave}</PageHeader>
      <div className="max-w-3xl">
        <Card title={l10n.getString("settings-display")}>
          <div className="flex flex-col divide-y divide-divider">
            <LanguageSetting
              language={settings.language}
              onChange={(language) => onChange({ language })}
            />
            <ThemeSetting choice={settings.theme} onChange={(theme) => onChange({ theme })} />
            <OvrLookSetting
              look={settings.ovr_look}
              onChange={(look) => onChange({ ovr_look: look })}
            />
          </div>
        </Card>
      </div>
    </>
  );
}
