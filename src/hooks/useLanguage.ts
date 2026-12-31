// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import type { FluentBundle } from "@fluent/bundle";
import { ReactLocalization } from "@fluent/react";
import { useEffect, useMemo } from "react";

/** The messages of a language. */
export function useLanguage(
  language: string,
  messagesFor: (tag: string) => FluentBundle,
): ReactLocalization {
  const l10n = useMemo(
    () => new ReactLocalization([messagesFor(language)]),
    [language, messagesFor],
  );

  // Screen readers choose their voice from this.
  useEffect(() => {
    document.documentElement.lang = language;
  }, [language]);

  return l10n;
}
