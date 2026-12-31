// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { Checkbox as Radix } from "radix-ui";
import { useId } from "react";
import { Icon } from "./Icon";

interface CheckboxProps {
  readonly label: string;
  /** "some" is for a box that stands for a group. */
  readonly checked: boolean | "some";
  readonly onChange: (checked: boolean) => void;
}

/** A yes or no that waits for Save. One that applies at once is a `Switch`. */
export function Checkbox({ label, checked, onChange }: CheckboxProps) {
  const id = useId();
  return (
    <label htmlFor={id} className="flex min-h-11 cursor-pointer items-center gap-3">
      <Radix.Root
        id={id}
        checked={checked === "some" ? "indeterminate" : checked}
        onCheckedChange={(next) => onChange(next === true)}
        className="grid size-5.5 shrink-0 place-items-center border border-control bg-base-surface text-on-action data-[state=checked]:border-link data-[state=indeterminate]:border-link data-[state=checked]:bg-action data-[state=indeterminate]:bg-action"
      >
        <Radix.Indicator>
          <Icon name={checked === "some" ? "remove-one" : "done"} size="small" />
        </Radix.Indicator>
      </Radix.Root>
      {label}
    </label>
  );
}
