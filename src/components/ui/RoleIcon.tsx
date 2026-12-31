// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { Icon } from "./Icon";
import type { IconName } from "./icons";
import { StatusTile } from "./StatusTile";

interface RoleIconProps {
  readonly icon: IconName;
  readonly word: string;
  readonly showWord?: boolean;
}

/** The role someone plays. The genre gives the icon and the word. */
export function RoleIcon({ icon, word, showWord = true }: RoleIconProps) {
  return (
    <span className="text-muted">
      <StatusTile word={word} showWord={showWord} look="">
        <Icon name={icon} />
      </StatusTile>
    </span>
  );
}
