// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import type { FluentBundle } from "@fluent/bundle";
import { ReactLocalization } from "@fluent/react";
import { useEffect, useMemo, useState } from "react";

/** The language in use, its messages, and a way to change it. */
export function useLanguage(initial: () => string, messagesFor: (tag: string) => FluentBundle) {
  const [language, setLanguage] = useState(initial);
  const l10n = useMemo(
    () => new ReactLocalization([messagesFor(language)]),
    [language, messagesFor],
  );

  // Screen readers choose their voice from this.
  useEffect(() => {
    document.documentElement.lang = language;
  }, [language]);

  return { language, setLanguage, l10n };
}
