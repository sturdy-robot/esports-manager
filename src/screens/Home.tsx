// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { Localized, useLocalization } from "@fluent/react";
import type { ReactNode } from "react";
import { Button } from "../components/ui/Button";
import { PageHeader } from "../components/ui/PageHeader";
import { useAbout } from "../hooks/useAbout";

interface HomeProps {
  readonly notice: ReactNode;
  readonly hasCareer: boolean;
  readonly onResume: () => void;
  readonly onOpenSettings: () => void;
}

/** A placeholder until the main menu and New Game exist. */
export function Home({ notice, hasCareer, onResume, onOpenSettings }: HomeProps) {
  const { l10n } = useLocalization();
  return (
    <main className="mx-auto flex min-h-window max-w-xl flex-col justify-center gap-6 p-6">
      {notice}
      <PageHeader title={l10n.getString("app-title")} />
      <Localized id="app-restarting">
        <p />
      </Localized>
      {hasCareer && (
        <Button
          kind="main"
          label={l10n.getString("home-resume")}
          icon="resume"
          onPress={onResume}
        />
      )}
      <Button label={l10n.getString("place-settings")} icon="settings" onPress={onOpenSettings} />
      <Version />
    </main>
  );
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
