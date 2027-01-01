// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import { isIn } from "../../lib/address";
import { type Place, PlaceLink } from "./PlaceLink";

interface BottomBarProps {
  /** Five at most. */
  readonly places: readonly Place[];
  readonly current: string;
  /** With very large text, only the current place has its word. */
  readonly showWords: boolean;
}

/** The sidebar of a small window. */
export function BottomBar({ places, current, showWords }: BottomBarProps) {
  const { l10n } = useLocalization();
  return (
    <nav aria-label={l10n.getString("bars-main")} className="bg-sunken px-1">
      <ul className="flex">
        {places.map((place) => {
          const isCurrent = [place.href, ...(place.holds ?? [])].some((href) =>
            isIn(href, current),
          );
          return (
            <li
              key={place.href}
              // Large text needs more room for its one word than an equal share.
              className={isCurrent && !showWords ? "max-w-[40%] flex-none" : "min-w-0 flex-auto"}
            >
              <PlaceLink
                place={place}
                isCurrent={isCurrent}
                look="tab"
                showWord={showWords || isCurrent}
              />
            </li>
          );
        })}
      </ul>
    </nav>
  );
}
