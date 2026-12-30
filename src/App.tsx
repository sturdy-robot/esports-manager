// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { LocalizationProvider, ReactLocalization } from "@fluent/react";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { useEffect, useMemo, useState } from "react";
import { availableLanguages, messagesFor, pickLanguage } from "./lib/languages";
import { Home } from "./screens/Home";

const queries = new QueryClient();
const languages = availableLanguages(import.meta.env.PROD);

export function App() {
  const [language, setLanguage] = useState(() => pickLanguage(navigator.languages));
  const l10n = useMemo(() => new ReactLocalization([messagesFor(language)]), [language]);

  // Screen readers choose their voice from this.
  useEffect(() => {
    document.documentElement.lang = language;
  }, [language]);

  return (
    <QueryClientProvider client={queries}>
      <LocalizationProvider l10n={l10n}>
        <Home language={language} languages={languages} onLanguageChange={setLanguage} />
      </LocalizationProvider>
    </QueryClientProvider>
  );
}
