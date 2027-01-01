// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import trophy from "../../assets/trophy.svg";
import { isIn } from "../../lib/address";
import { IconButton } from "./IconButton";
import { type Place, PlaceLink } from "./PlaceLink";

/** Places that belong together. The first ones have no title. */
export interface PlaceGroup {
  readonly title?: string;
  readonly places: readonly Place[];
}

interface SidebarProps {
  readonly groups: readonly PlaceGroup[];
  /** Always in view at the bottom, such as the settings. */
  readonly fixed: readonly Place[];
  readonly current: string;
  readonly showWords: boolean;
  /** Leave it out when there is no room for words. */
  readonly onToggle?: (() => void) | undefined;
}

export function Sidebar({ groups, fixed, current, showWords, onToggle }: SidebarProps) {
  const { l10n } = useLocalization();
  const list = ({ title, places }: PlaceGroup) => (
    <ul key={places[0]?.href} aria-label={title} className="flex flex-col gap-0.5">
      {places.map((place) => (
        <li key={place.href}>
          <PlaceLink
            place={place}
            isCurrent={isIn(place.href, current)}
            look={showWords ? "row" : "icon"}
            showWord={showWords}
          />
        </li>
      ))}
    </ul>
  );
  return (
    <nav
      aria-label={l10n.getString("bars-main")}
      className={`flex shrink-0 flex-col gap-2 bg-sunken py-3 ${showWords ? "w-54" : "w-17"}`}
    >
      <div
        className={`flex min-h-11 items-center gap-2.5 px-4 font-semibold ${showWords ? "" : "justify-center"}`}
      >
        <img src={trophy} alt="" className="size-9 shrink-0" />
        <span className={showWords ? "min-w-0 break-words" : "sr-only"}>
          {l10n.getString("app-title")}
        </span>
      </div>
      <div className="min-h-0 grow overflow-y-auto px-3 py-1">
        {groups.map((group) => (
          <div key={group.places[0]?.href}>
            {group.title !== undefined &&
              (showWords ? (
                <p aria-hidden="true" className="px-2.5 pt-3 pb-0.5 text-label text-muted">
                  {group.title}
                </p>
              ) : (
                <hr className="mx-2 my-2 border-divider" />
              ))}
            {list(group)}
          </div>
        ))}
      </div>
      <div className="mx-3 border-divider border-t pt-2">{list({ places: fixed })}</div>
      {onToggle && (
        <div className={`flex px-3 ${showWords ? "justify-end" : "justify-center"}`}>
          <IconButton
            icon="sidebar"
            label={showWords ? l10n.getString("bars-collapse") : l10n.getString("bars-expand")}
            onPress={onToggle}
          />
        </div>
      )}
    </nav>
  );
}
