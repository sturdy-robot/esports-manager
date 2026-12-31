// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import { availableLanguages } from "../lib/languages";
import { Select } from "./ui/Select";

const OPTIONS = availableLanguages(import.meta.env.PROD).map(({ tag, name }) => ({
  value: tag,
  label: name,
  lang: tag,
}));

interface LanguageSelectProps {
  readonly language: string;
  readonly onChange: (tag: string) => void;
}

/** Each language is written in itself, so its speakers can find it. */
export function LanguageSelect({ language, onChange }: LanguageSelectProps) {
  const { l10n } = useLocalization();
  return (
    <Select
      label={l10n.getString("language-label")}
      value={language}
      options={OPTIONS}
      onChange={onChange}
    />
  );
}
