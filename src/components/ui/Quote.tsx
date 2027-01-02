// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";

interface QuoteProps {
  /** The exact words, without quotation marks. */
  readonly text: string;
}

/** What someone said. The text before or after it says who. */
export function Quote({ text }: QuoteProps) {
  const { l10n } = useLocalization();
  return (
    <blockquote className="break-words border-control border-s-2 ps-4 leading-relaxed">
      {l10n.getString("quoted", { text })}
    </blockquote>
  );
}
