// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import { Switch as Radix } from "radix-ui";
import type { ControlWords } from "./Field";

interface SwitchProps {
  readonly words: ControlWords;
  readonly isOn: boolean;
  readonly onChange: (isOn: boolean) => void;
}

/** A yes or no that applies at once. One that waits for Save is a `Checkbox`. */
export function Switch({ words, isOn, onChange }: SwitchProps) {
  const { l10n } = useLocalization();
  return (
    <Radix.Root
      {...words}
      checked={isOn}
      onCheckedChange={onChange}
      className="group inline-flex min-h-11 items-center gap-3"
    >
      <span className="flex h-6 w-11 shrink-0 items-center border border-control bg-base-surface px-0.75 group-data-[state=checked]:justify-end group-data-[state=checked]:border-link group-data-[state=checked]:bg-action">
        <Radix.Thumb className="size-4 bg-muted data-[state=checked]:bg-on-action" />
      </span>
      {isOn ? l10n.getString("switch-on") : l10n.getString("switch-off")}
    </Radix.Root>
  );
}
