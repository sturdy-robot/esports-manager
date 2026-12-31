// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { LocalizationProvider } from "@fluent/react";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { useState } from "react";
import { NameTips } from "./components/ui/NameTip";
import { type OvrLook, OvrLookContext } from "./components/ui/Ovr";
import { useLanguage } from "./hooks/useLanguage";
import { useTheme } from "./hooks/useTheme";
import { messagesFor, pickLanguage } from "./lib/languages";
import { Pages } from "./screens/Pages";

// Rust is on the same computer, so asking again at once gives the same answer.
const queries = new QueryClient({ defaultOptions: { queries: { retry: false } } });
const systemLanguage = () => pickLanguage(navigator.languages);

export function App() {
  const { language, setLanguage, l10n } = useLanguage(systemLanguage, messagesFor);
  const { theme, themeChoice, chooseTheme, switchTheme } = useTheme();
  const [ovrLook, setOvrLook] = useState<OvrLook>("numbers");
  const settings = { language, setLanguage, themeChoice, chooseTheme, ovrLook, setOvrLook };
  return (
    <QueryClientProvider client={queries}>
      <LocalizationProvider l10n={l10n}>
        <NameTips>
          <OvrLookContext value={ovrLook}>
            <Pages settings={settings} theme={theme} onThemeSwitch={switchTheme} />
          </OvrLookContext>
        </NameTips>
      </LocalizationProvider>
    </QueryClientProvider>
  );
}
