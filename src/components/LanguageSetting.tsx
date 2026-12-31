// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import { availableLanguages } from "../lib/languages";
import { Select } from "./ui/Select";
import { Setting } from "./ui/Setting";

const OPTIONS = availableLanguages(import.meta.env.PROD).map(({ tag, name }) => ({
  value: tag,
  label: name,
  lang: tag,
}));

interface LanguageSettingProps {
  readonly language: string;
  readonly onChange: (tag: string) => void;
}

/** Each language is written in itself, so its speakers can find it. */
export function LanguageSetting({ language, onChange }: LanguageSettingProps) {
  const { l10n } = useLocalization();
  return (
    <Setting name={l10n.getString("language-label")}>
      {(words) => <Select words={words} value={language} options={OPTIONS} onChange={onChange} />}
    </Setting>
  );
}
