// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { Tooltip } from "radix-ui";
import { useLongPress } from "../../hooks/useLongPress";
import { Icon } from "./Icon";
import type { IconName } from "./icons";

interface IconButtonProps {
  /** Screen readers say it. Sighted users see it on hover, focus and a long press. */
  readonly label: string;
  readonly icon: IconName;
  readonly onPress: () => void;
}

/** A well-known action where a word doesn't fit. */
export function IconButton({ label, icon, onPress }: IconButtonProps) {
  const { isOpen, setOpen, touch } = useLongPress(onPress);
  return (
    <Tooltip.Provider>
      <Tooltip.Root open={isOpen} onOpenChange={setOpen}>
        <Tooltip.Trigger
          type="button"
          aria-label={label}
          className="inline-grid size-11 shrink-0 select-none place-items-center text-muted hover:bg-active hover:text-primary active:bg-sunken"
          {...touch}
        >
          <Icon name={icon} />
        </Tooltip.Trigger>
        <Tooltip.Portal>
          <Tooltip.Content
            sideOffset={6}
            collisionPadding={8}
            className="z-10 max-w-64 border border-control bg-raised px-3 py-2 text-primary"
          >
            {label}
          </Tooltip.Content>
        </Tooltip.Portal>
      </Tooltip.Root>
    </Tooltip.Provider>
  );
}
