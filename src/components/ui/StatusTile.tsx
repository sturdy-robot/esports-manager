// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import type { ReactNode } from "react";
import { NameTip } from "./NameTip";

interface StatusTileProps {
  readonly word: string;
  /** The user chooses where the word is beside the picture (docs/specs/settings.md). */
  readonly showWord: boolean;
  readonly look: string;
  readonly children: ReactNode;
}

/** A small picture that stands for a word. Screen readers always say the word. */
export function StatusTile({ word, showWord, look, children }: StatusTileProps) {
  const tile = `inline-grid size-6 shrink-0 select-none place-items-center ${look}`;
  if (showWord) {
    return (
      <span className="inline-flex items-center gap-2">
        <NameTip name={word}>
          <span aria-hidden="true" className={tile}>
            {children}
          </span>
        </NameTip>
        {word}
      </span>
    );
  }
  return (
    <NameTip name={word}>
      {/* biome-ignore lint/a11y/noNoninteractiveTabindex: the keyboard must reach the name too (SETT-006) */}
      <span role="img" aria-label={word} tabIndex={0} className={tile}>
        {children}
      </span>
    </NameTip>
  );
}
