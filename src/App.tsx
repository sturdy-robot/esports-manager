// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { LocalizationProvider } from "@fluent/react";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { NameTips } from "./components/ui/NameTip";
import { useLanguage } from "./hooks/useLanguage";
import { messagesFor, pickLanguage } from "./lib/languages";
import { Home } from "./screens/Home";

const queries = new QueryClient();
const systemLanguage = () => pickLanguage(navigator.languages);

export function App() {
  const { language, setLanguage, l10n } = useLanguage(systemLanguage, messagesFor);
  return (
    <QueryClientProvider client={queries}>
      <LocalizationProvider l10n={l10n}>
        <NameTips>
          <Home language={language} onLanguageChange={setLanguage} />
        </NameTips>
      </LocalizationProvider>
    </QueryClientProvider>
  );
}
