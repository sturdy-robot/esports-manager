// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { Localized, useLocalization } from "@fluent/react";
import { Select } from "../components/ui/Select";
import { useAbout } from "../hooks/useAbout";
import type { Language } from "../lib/languages";

interface HomeProps {
  readonly language: string;
  readonly languages: readonly Language[];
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
export function Home({ language, languages, onLanguageChange }: HomeProps) {
  const { l10n } = useLocalization();
  return (
    <main className="mx-auto flex min-h-screen max-w-xl flex-col justify-center gap-6 p-6">
      <h1 className="break-words font-bold text-3xl">{l10n.getString("app-title")}</h1>
      <Localized id="app-restarting">
        <p />
      </Localized>
      <Select
        label={l10n.getString("language-label")}
        value={language}
        options={languages.map(({ tag, name }) => ({ value: tag, label: name, lang: tag }))}
        onChange={onLanguageChange}
      />
      <Version />
    </main>
  );
}
