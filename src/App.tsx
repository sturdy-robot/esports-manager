// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { LocalizationProvider } from "@fluent/react";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { SettingsNotice } from "./components/SettingsNotice";
import { NameTips } from "./components/ui/NameTip";
import { OvrLookContext } from "./components/ui/Ovr";
import { useLanguage } from "./hooks/useLanguage";
import { useSettings } from "./hooks/useSettings";
import { useTheme } from "./hooks/useTheme";
import { languageToUse, messagesFor } from "./lib/languages";
import { otherTheme } from "./lib/theme";
import { Pages } from "./screens/Pages";

const queries = new QueryClient({
  defaultOptions: {
    // Rust is on the same computer, so asking again at once gives the same
    // answer, and the game works without the internet.
    queries: { retry: false, networkMode: "always" },
    mutations: { networkMode: "always" },
  },
});

export function App() {
  return (
    <QueryClientProvider client={queries}>
      <Game />
    </QueryClientProvider>
  );
}

function Game() {
  const { start, change, notSaved, forgetBroken } = useSettings();
  const settings = start.data?.settings;
  const language = languageToUse(settings?.language, navigator.languages, import.meta.env.PROD);
  const l10n = useLanguage(language, messagesFor);
  const theme = useTheme(settings?.theme ?? "system");

  // Waiting shows nothing, so the game never opens in the wrong colours.
  if (start.isPending) {
    return null;
  }
  if (!settings) {
    return <p role="alert">{l10n.getString("app-failed")}</p>;
  }
  return (
    <LocalizationProvider l10n={l10n}>
      <NameTips>
        <OvrLookContext value={settings.ovr_look}>
          <Pages
            settings={{ ...settings, language }}
            onSettingsChange={change}
            theme={theme}
            onThemeSwitch={() => change({ theme: otherTheme(theme) })}
            notice={
              <SettingsNotice
                notSaved={notSaved}
                broken={start.data?.broken ?? null}
                onSaveAgain={() => change({})}
                onRead={forgetBroken}
              />
            }
          />
        </OvrLookContext>
      </NameTips>
    </LocalizationProvider>
  );
}
