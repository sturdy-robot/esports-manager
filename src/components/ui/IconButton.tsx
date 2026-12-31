// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { Icon } from "./Icon";
import type { IconName } from "./icons";
import { NameTip } from "./NameTip";

interface IconButtonProps {
  /** Screen readers say it. Sighted users see it on hover, focus and a long press. */
  readonly label: string;
  readonly icon: IconName;
  readonly onPress: () => void;
}

/** A well-known action where a word doesn't fit. */
export function IconButton({ label, icon, onPress }: IconButtonProps) {
  return (
    <NameTip name={label} onPress={onPress}>
      <button
        type="button"
        aria-label={label}
        className="inline-grid size-11 shrink-0 select-none place-items-center text-muted hover:bg-active hover:text-primary active:bg-sunken"
      >
        <Icon name={icon} />
      </button>
    </NameTip>
  );
}
