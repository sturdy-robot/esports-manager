// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { Localized, useLocalization } from "@fluent/react";
import { LanguageSelect } from "../components/LanguageSelect";
import { ThemeSwitch } from "../components/ThemeSwitch";
import { PageHeader } from "../components/ui/PageHeader";
import { useAbout } from "../hooks/useAbout";

interface HomeProps {
  readonly language: string;
  readonly onLanguageChange: (tag: string) => void;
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

/** A placeholder until the first mockup is approved. */
export function Home({ language, onLanguageChange }: HomeProps) {
  const { l10n } = useLocalization();
  return (
    <main className="mx-auto flex min-h-screen max-w-xl flex-col justify-center gap-6 p-6">
      <PageHeader title={l10n.getString("app-title")}>
        <ThemeSwitch />
      </PageHeader>
      <Localized id="app-restarting">
        <p />
      </Localized>
      <LanguageSelect language={language} onChange={onLanguageChange} />
      <Version />
    </main>
  );
}
