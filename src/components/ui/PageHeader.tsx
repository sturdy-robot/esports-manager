// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import type { ReactNode } from "react";

interface PageHeaderProps {
  readonly title: string;
  /** A name keeps its own small letters, but a date starts with a capital one. */
  readonly isSentence?: boolean;
  /** What the page is about, such as a logo. */
  readonly picture?: ReactNode;
  /** A line or two under the title. */
  readonly detail?: ReactNode;
  /** What changes how the page looks, such as a `ViewSwitch`. */
  readonly beside?: ReactNode;
  /** The page's facts or buttons, at the end. */
  readonly children?: ReactNode;
}

/** The page's title and its controls. Opening a page focuses the title. */
export function PageHeader({
  title,
  isSentence = false,
  picture,
  detail,
  beside,
  children,
}: PageHeaderProps) {
  return (
    <div className="flex flex-wrap items-center justify-between gap-x-6 gap-y-3">
      <div className="flex min-w-0 grow flex-wrap items-center justify-between gap-x-6 gap-y-2 sm:justify-start">
        <div className="flex min-w-0 items-center gap-3.5">
          {picture}
          <div className="min-w-0">
            <h1
              tabIndex={-1}
              className={`break-words font-semibold text-page ${isSentence ? "first-letter:uppercase" : ""}`}
            >
              {title}
            </h1>
            {detail && <div className="break-words text-muted">{detail}</div>}
          </div>
        </div>
        {beside}
      </div>
      {children}
    </div>
  );
}
