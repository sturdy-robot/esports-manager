// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { type ReactNode, useId } from "react";
import { Icon } from "./Icon";

interface CardHeadProps {
  /** Words, where a name in them can be a link. */
  readonly title: ReactNode;
  /** One fact beside the title, such as a date. */
  readonly detail?: string;
  /** The page with everything about it. */
  readonly link?: { readonly label: string; readonly href: string };
  /** The same, for a part of this page, such as a tab. */
  readonly part?: { readonly label: string; readonly onOpen: () => void };
}

const LINK =
  "-my-3 inline-flex min-h-11 min-w-11 items-center justify-end gap-1 text-link hover:underline";

/** The title of a card, for one that draws its own frame. */
export function CardHead({
  id,
  title,
  detail,
  link,
  part,
}: CardHeadProps & { readonly id: string }) {
  return (
    <div className="flex flex-wrap items-baseline justify-between gap-x-4">
      <h2 id={id} className="min-w-0 break-words font-semibold text-card">
        {title}
      </h2>
      {detail && <p className="text-muted first-letter:uppercase">{detail}</p>}
      {link && (
        <a href={link.href} className={LINK}>
          <span className="min-w-0 break-words">{link.label}</span>
          <Icon name="right" />
        </a>
      )}
      {part && (
        <button type="button" onClick={part.onOpen} className={LINK}>
          <span className="min-w-0 break-words">{part.label}</span>
          <Icon name="right" />
        </button>
      )}
    </div>
  );
}

interface CardProps extends CardHeadProps {
  readonly children: ReactNode;
}

/** A group of content with a title. Never inside another card. */
export function Card({ children, ...head }: CardProps) {
  const id = useId();
  return (
    <section aria-labelledby={id} className="flex min-w-0 flex-col gap-3 bg-raised px-5 py-4">
      <CardHead id={id} {...head} />
      {children}
    </section>
  );
}
