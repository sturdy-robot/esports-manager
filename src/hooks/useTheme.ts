// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useEffect, useState, useSyncExternalStore } from "react";
import { otherTheme, type Theme, themeInUse } from "../lib/theme";

const systemIsDark = window.matchMedia("(prefers-color-scheme: dark)");

function onSystemChange(notify: () => void): () => void {
  systemIsDark.addEventListener("change", notify);
  return () => systemIsDark.removeEventListener("change", notify);
}

/**
 * The colours in use, and a way to switch them. The choice lasts until the
 * game closes. Keeping it needs the settings file of ADR 0009.
 */
export function useTheme(): { readonly theme: Theme; readonly switchTheme: () => void } {
  const [chosen, setChosen] = useState<Theme>();
  const isDark = useSyncExternalStore(onSystemChange, () => systemIsDark.matches);
  const theme = themeInUse(chosen, isDark);

  // tokens.css reads it.
  useEffect(() => {
    document.documentElement.dataset.theme = theme;
  }, [theme]);

  return { theme, switchTheme: () => setChosen(otherTheme(theme)) };
}
