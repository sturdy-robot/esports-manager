// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import type { ReactNode } from "react";

interface PageHeaderProps {
  readonly title: string;
  readonly children: ReactNode;
}

/** The page's title, with its controls at the end. Opening a page focuses the title. */
export function PageHeader({ title, children }: PageHeaderProps) {
  return (
    <div className="flex items-start justify-between gap-4">
      <h1 tabIndex={-1} className="min-w-0 break-words font-semibold text-page">
        {title}
      </h1>
      {children}
    </div>
  );
}
