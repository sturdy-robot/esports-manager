// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import type { ReactNode } from "react";

interface StatusTileProps {
  readonly word: string;
  /** Tables show the tile alone. Everywhere else has room for the word. */
  readonly showWord: boolean;
  readonly look: string;
  readonly children: ReactNode;
}

/** A small picture that stands for a word. Screen readers always say the word. */
export function StatusTile({ word, showWord, look, children }: StatusTileProps) {
  const tile = (
    <span className={`grid size-6 shrink-0 place-items-center ${look}`}>{children}</span>
  );
  if (!showWord) {
    return (
      <span role="img" aria-label={word} title={word} className="inline-grid">
        {tile}
      </span>
    );
  }
  return (
    <span className="inline-flex items-center gap-2">
      {tile}
      {word}
    </span>
  );
}
