// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import type { ThemeChoice } from "../lib/theme";
import { SegmentedChoice } from "./ui/SegmentedChoice";
import { Setting } from "./ui/Setting";

interface ThemeSettingProps {
  readonly choice: ThemeChoice;
  readonly onChange: (choice: ThemeChoice) => void;
}

/** The colours of the whole game. */
export function ThemeSetting({ choice, onChange }: ThemeSettingProps) {
  const { l10n } = useLocalization();
  return (
    <Setting name={l10n.getString("theme-label")} help={l10n.getString("theme-help")}>
      {(words) => (
        <SegmentedChoice
          words={words}
          value={choice}
          onChange={onChange}
          options={[
            { value: "system", label: l10n.getString("theme-system") },
            { value: "light", label: l10n.getString("theme-light") },
            { value: "dark", label: l10n.getString("theme-dark") },
          ]}
        />
      )}
    </Setting>
  );
}
