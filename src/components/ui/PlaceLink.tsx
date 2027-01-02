// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import { isIn } from "../../lib/address";
import { Icon } from "./Icon";
import type { IconName } from "./icons";
import { NameTip } from "./NameTip";

/** A page that the bars open. */
export interface Place {
  readonly name: string;
  readonly icon: IconName;
  /** Its address, such as `#/squad`. */
  readonly href: string;
  /** The addresses of other pages that open from it. */
  readonly holds?: readonly string[];
  /** How many things there need the user. */
  readonly waiting?: number;
}

/** Whether the page in view is the place, or opens from it. */
export function holds(place: Place, current: string): boolean {
  return [place.href, ...(place.holds ?? [])].some((href) => isIn(href, current));
}

const LOOKS = {
  /** In the sidebar, with the line at the start. */
  row: "gap-3 border-s-3 ps-2 pe-2.5",
  /** In the sidebar without words. */
  icon: "justify-center border-s-3 pe-0.75",
  /** In the bottom bar, with the line at the top. */
  tab: "flex-col justify-center gap-0.5 border-t-3 px-0.5 pb-1 text-center text-label",
} as const;

interface PlaceLinkProps {
  readonly place: Place;
  readonly isCurrent: boolean;
  readonly look: keyof typeof LOOKS;
  /** Without the word, the name shows on hover, focus and a long press. */
  readonly showWord: boolean;
}

export function PlaceLink({ place, isCurrent, look, showWord }: PlaceLinkProps) {
  const { l10n } = useLocalization();
  const { name, icon, href, waiting = 0 } = place;
  const link = (
    <a
      href={href}
      aria-current={isCurrent ? "page" : undefined}
      className={`relative flex min-h-11 min-w-0 select-none items-center border-transparent font-medium text-muted hover:bg-active hover:text-primary aria-[current]:border-link aria-[current]:font-semibold aria-[current]:text-primary ${look === "tab" ? "" : "aria-[current]:bg-active"} ${LOOKS[look]}`}
    >
      <span className={isCurrent ? "text-link" : ""}>
        <Icon name={icon} />
      </span>
      <span className={showWord ? "min-w-0 max-w-full break-words" : "sr-only"}>{name}</span>
      {waiting > 0 && (
        <>
          <span
            aria-hidden="true"
            className={`grid place-items-center bg-action-soft px-1 font-semibold text-link ${look === "row" ? "ms-auto min-w-5.5 text-label" : "absolute end-0 top-0 min-w-4.5 text-[0.75rem] leading-4.5"}`}
          >
            {waiting}
          </span>
          <span className="sr-only">{l10n.getString("place-waiting", { count: waiting })}</span>
        </>
      )}
    </a>
  );
  return showWord ? (
    link
  ) : (
    <NameTip name={name} isBeside={look === "icon"}>
      {link}
    </NameTip>
  );
}
