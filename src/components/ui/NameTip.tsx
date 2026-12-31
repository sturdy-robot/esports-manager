// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { Tooltip } from "radix-ui";
import type { ReactElement, ReactNode } from "react";
import { useLongPress } from "../../hooks/useLongPress";

/** Goes once around the whole page, so moving between icons shows the next name at once. */
export function NameTips({ children }: { readonly children: ReactNode }) {
  return <Tooltip.Provider>{children}</Tooltip.Provider>;
}

interface NameTipProps {
  readonly name: string;
  /** Leave it out for a picture that can't be pressed. */
  readonly onPress?: (() => void) | undefined;
  /** In a column of icons, the name goes beside its icon, so it covers no other. */
  readonly isBeside?: boolean;
  /** One element that passes its props on to the DOM. */
  readonly children: ReactElement;
}

/** Shows the name of an icon on hover, focus and a long press. */
export function NameTip({ name, onPress, isBeside = false, children }: NameTipProps) {
  const { isOpen, setOpen, touch } = useLongPress(onPress);
  return (
    <Tooltip.Root open={isOpen} onOpenChange={setOpen}>
      <Tooltip.Trigger asChild {...touch}>
        {children}
      </Tooltip.Trigger>
      <Tooltip.Portal>
        <Tooltip.Content
          side={isBeside ? "right" : "top"}
          sideOffset={6}
          collisionPadding={8}
          className="z-10 max-w-64 border border-control bg-raised px-3 py-2 text-primary"
        >
          {name}
        </Tooltip.Content>
      </Tooltip.Portal>
    </Tooltip.Root>
  );
}
