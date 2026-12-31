// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

export type Theme = "light" | "dark";

/** The user's choice, or the system's when there is none. */
export function themeInUse(chosen: Theme | undefined, systemIsDark: boolean): Theme {
  return chosen ?? (systemIsDark ? "dark" : "light");
}

export function otherTheme(theme: Theme): Theme {
  return theme === "dark" ? "light" : "dark";
}
