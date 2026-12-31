// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { Button } from "./Button";
import { Icon } from "./Icon";
import type { IconName } from "./icons";

const KINDS = {
  warning: { role: "status", edge: "border-warning", ink: "text-warning" },
  error: { role: "alert", edge: "border-danger", ink: "text-danger" },
} as const;

interface BannerProps {
  readonly kind: keyof typeof KINDS;
  /** What happened, as a whole sentence. */
  readonly title: string;
  /** What it means, or what the user can do. */
  readonly help: string;
  readonly action: {
    readonly label: string;
    readonly icon: IconName;
    readonly onPress: () => void;
  };
}

/** A lasting message at the top of a page. Show one at a time. */
export function Banner({ kind, title, help, action }: BannerProps) {
  const { role, edge, ink } = KINDS[kind];
  return (
    <div
      role={role}
      className={`flex flex-wrap items-center gap-x-3 gap-y-2 border bg-raised py-2 ps-4 pe-2 ${edge}`}
    >
      <div className="flex min-w-0 flex-1 basis-56 gap-3">
        <span className={ink}>
          <Icon name="warning" />
        </span>
        <p className="min-w-0 break-words">
          <strong className="font-semibold">{title}</strong> {help}
        </p>
      </div>
      <Button kind="quiet" label={action.label} icon={action.icon} onPress={action.onPress} />
    </div>
  );
}
