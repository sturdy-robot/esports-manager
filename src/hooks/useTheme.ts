// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useEffect, useState, useSyncExternalStore } from "react";
import { otherTheme, type ThemeChoice, themeInUse } from "../lib/theme";

const systemIsDark = window.matchMedia("(prefers-color-scheme: dark)");

function onSystemChange(notify: () => void): () => void {
  systemIsDark.addEventListener("change", notify);
  return () => systemIsDark.removeEventListener("change", notify);
}

/**
 * The colours in use, and two ways to change them. The choice lasts until the
 * game closes. Keeping it needs the settings file of ADR 0009.
 */
export function useTheme() {
  const [themeChoice, chooseTheme] = useState<ThemeChoice>("system");
  const isDark = useSyncExternalStore(onSystemChange, () => systemIsDark.matches);
  const theme = themeInUse(themeChoice, isDark);

  // tokens.css reads it.
  useEffect(() => {
    document.documentElement.dataset.theme = theme;
  }, [theme]);

  return { theme, themeChoice, chooseTheme, switchTheme: () => chooseTheme(otherTheme(theme)) };
}
