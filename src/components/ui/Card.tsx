// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { type ReactNode, useId } from "react";

interface CardProps {
  readonly title: string;
  readonly children: ReactNode;
}

/** A group of content with a title. Never inside another card. */
export function Card({ title, children }: CardProps) {
  const id = useId();
  return (
    <section aria-labelledby={id} className="flex min-w-0 flex-col gap-3 bg-raised px-5 py-4">
      <h2 id={id} className="break-words font-semibold text-card">
        {title}
      </h2>
      {children}
    </section>
  );
}
