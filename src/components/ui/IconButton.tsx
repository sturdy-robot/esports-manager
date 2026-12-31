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
  /** Has a line around it, for a step that people press many times. */
  readonly isFramed?: boolean;
}

type IconButtonProps = CommonProps &
  (
    | { readonly onPress: () => void; readonly isUnavailable?: false }
    | { readonly onPress?: never; readonly isUnavailable: true }
  );

/** A well-known action where a word doesn't fit. */
export function IconButton({
  label,
  icon,
  onPress,
  isFramed = false,
  isUnavailable = false,
}: IconButtonProps) {
  const frame = isFramed ? "border border-control" : "";
  const look = isUnavailable
    ? "border border-control border-dashed"
    : "hover:bg-active hover:text-primary active:bg-sunken";
  return (
    <NameTip name={label} onPress={onPress}>
      <button
        type="button"
        aria-label={label}
        aria-disabled={isUnavailable}
        className={`inline-grid size-11 shrink-0 select-none place-items-center text-muted aria-disabled:cursor-default ${frame} ${look}`}
      >
        <Icon name={icon} />
      </button>
    </NameTip>
  );
}
