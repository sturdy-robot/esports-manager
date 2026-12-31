// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import { useTheme } from "../hooks/useTheme";
import { IconButton } from "./ui/IconButton";

/** Switches between the dark and the light colours. */
export function ThemeSwitch() {
  const { l10n } = useLocalization();
  const { theme, switchTheme } = useTheme();
  return theme === "dark" ? (
    <IconButton icon="light" label={l10n.getString("theme-to-light")} onPress={switchTheme} />
  ) : (
    <IconButton icon="dark" label={l10n.getString("theme-to-dark")} onPress={switchTheme} />
  );
}
