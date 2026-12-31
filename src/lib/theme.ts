// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import type { ThemeChoice } from "../bindings";

export type Theme = "light" | "dark";

export function themeInUse(choice: ThemeChoice, systemIsDark: boolean): Theme {
  if (choice !== "system") {
    return choice;
  }
  return systemIsDark ? "dark" : "light";
}

export function otherTheme(theme: Theme): Theme {
  return theme === "dark" ? "light" : "dark";
}
