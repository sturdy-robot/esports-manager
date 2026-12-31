// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useEffect, useSyncExternalStore } from "react";
import type { ThemeChoice } from "../bindings";
import { type Theme, themeInUse } from "../lib/theme";

const systemIsDark = window.matchMedia("(prefers-color-scheme: dark)");

function onSystemChange(notify: () => void): () => void {
  systemIsDark.addEventListener("change", notify);
  return () => systemIsDark.removeEventListener("change", notify);
}

/** The colours in use, for what the user chose. */
export function useTheme(choice: ThemeChoice): Theme {
  const isDark = useSyncExternalStore(onSystemChange, () => systemIsDark.matches);
  const theme = themeInUse(choice, isDark);

  // tokens.css reads it.
  useEffect(() => {
    document.documentElement.dataset.theme = theme;
  }, [theme]);

  return theme;
}
