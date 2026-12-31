// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { Localized, useLocalization } from "@fluent/react";
import { LanguageSelect } from "../components/LanguageSelect";
import { OvrLookSetting } from "../components/OvrLookSetting";
import { ThemeSwitch } from "../components/ThemeSwitch";
import { Button } from "../components/ui/Button";
import type { OvrLook } from "../components/ui/Ovr";
import { PageHeader } from "../components/ui/PageHeader";
import { useAbout } from "../hooks/useAbout";
import { useSquad } from "../hooks/useSquad";
import type { Theme } from "../lib/theme";

interface HomeProps {
  readonly language: string;
  readonly onLanguageChange: (tag: string) => void;
  readonly theme: Theme;
  readonly onThemeSwitch: () => void;
  readonly ovrLook: OvrLook;
  readonly onOvrLookChange: (look: OvrLook) => void;
  readonly onOpenSquad: () => void;
}

function Version() {
  const about = useAbout();
  if (about.isPending) {
    return (
      <Localized id="app-loading">
        <p role="status" />
      </Localized>
    );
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

/** A placeholder until the main menu, New Game and Settings exist. */
export function Home({
  language,
  onLanguageChange,
  theme,
  onThemeSwitch,
  ovrLook,
  onOvrLookChange,
  onOpenSquad,
}: HomeProps) {
  const { l10n } = useLocalization();
  const squad = useSquad();
  const isInCareer = squad.isError || Boolean(squad.data);
  return (
    <main className="mx-auto flex min-h-screen max-w-xl flex-col justify-center gap-6 p-6">
      <PageHeader title={l10n.getString("app-title")}>
        <ThemeSwitch theme={theme} onSwitch={onThemeSwitch} />
      </PageHeader>
      <Localized id="app-restarting">
        <p />
      </Localized>
      <LanguageSelect language={language} onChange={onLanguageChange} />
      <OvrLookSetting look={ovrLook} onChange={onOvrLookChange} />
      {isInCareer && (
        <Button
          kind="main"
          label={l10n.getString("squad-title")}
          icon="squad"
          onPress={onOpenSquad}
        />
      )}
      <Version />
    </main>
  );
}
