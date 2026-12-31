// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { Icon } from "./Icon";
import type { IconName } from "./icons";
import { NameTip } from "./NameTip";

interface CommonProps {
  /**
   * Screen readers say it. Sighted users see it on hover, focus and a long
   * press. When the button is unavailable, it also says why.
   */
  readonly label: string;
  readonly icon: IconName;
}

type IconButtonProps = CommonProps &
  (
    | { readonly onPress: () => void; readonly isUnavailable?: false }
    | { readonly onPress?: never; readonly isUnavailable: true }
  );

/** A well-known action where a word doesn't fit. */
export function IconButton({ label, icon, onPress, isUnavailable = false }: IconButtonProps) {
  const look = isUnavailable
    ? "border border-control border-dashed"
    : "hover:bg-active hover:text-primary active:bg-sunken";
  return (
    <NameTip name={label} onPress={onPress}>
      <button
        type="button"
        aria-label={label}
        aria-disabled={isUnavailable}
        className={`inline-grid size-11 shrink-0 select-none place-items-center text-muted aria-disabled:cursor-default ${look}`}
      >
        <Icon name={icon} />
      </button>
    </NameTip>
  );
}
