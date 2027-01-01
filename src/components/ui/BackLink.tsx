// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { Icon } from "./Icon";

interface BackLinkProps {
  /** The page it opens, such as "Tournaments". */
  readonly label: string;
  readonly href: string;
}

/** Leaves a detail page. */
export function BackLink({ label, href }: BackLinkProps) {
  return (
    <a
      href={href}
      className="-my-2 inline-flex min-h-11 max-w-full items-center gap-2 self-start text-link hover:underline"
    >
      <Icon name="back" />
      <span className="min-w-0 break-words">{label}</span>
    </a>
  );
}
