// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import type { Theme } from "../lib/theme";
import { IconButton } from "./ui/IconButton";

interface ThemeSwitchProps {
  readonly theme: Theme;
  readonly onSwitch: () => void;
}

/** Switches between the dark and the light colours. */
export function ThemeSwitch({ theme, onSwitch }: ThemeSwitchProps) {
  const { l10n } = useLocalization();
  return theme === "dark" ? (
    <IconButton icon="light" label={l10n.getString("theme-to-light")} onPress={onSwitch} />
  ) : (
    <IconButton icon="dark" label={l10n.getString("theme-to-dark")} onPress={onSwitch} />
  );
}
