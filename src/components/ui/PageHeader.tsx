// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import type { ReactNode } from "react";

interface PageHeaderProps {
  readonly title: string;
  /** What changes how the page looks, such as a `ViewSwitch`. */
  readonly beside?: ReactNode;
  /** The page's facts or buttons, at the end. */
  readonly children?: ReactNode;
}

/** The page's title and its controls. Opening a page focuses the title. */
export function PageHeader({ title, beside, children }: PageHeaderProps) {
  return (
    <div className="flex flex-wrap items-center justify-between gap-x-6 gap-y-3">
      <div className="flex min-w-0 grow flex-wrap items-center justify-between gap-x-6 gap-y-2 sm:justify-start">
        <h1 tabIndex={-1} className="min-w-0 break-words font-semibold text-page">
          {title}
        </h1>
        {beside}
      </div>
      {children}
    </div>
  );
}
