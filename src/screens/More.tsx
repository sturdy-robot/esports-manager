// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import { placesOf } from "../components/places";
import { Icon } from "../components/ui/Icon";
import { PageHeader } from "../components/ui/PageHeader";

/** The places that the bar of a small window has no room for. */
export function More() {
  const { l10n } = useLocalization();
  const { others } = placesOf(l10n, 0);
  return (
    <>
      <PageHeader title={l10n.getString("place-more")} />
      <nav aria-label={l10n.getString("place-more")} className="flex flex-col gap-3">
        {others.map((places) => (
          <ul key={places[0]?.href} className="bg-raised px-4">
            {places.map(({ name, icon, href }) => (
              <li key={href} className="border-divider border-t first:border-t-0">
                <a href={href} className="flex min-h-14 items-center gap-3 font-medium">
                  <span className="text-muted">
                    <Icon name={icon} />
                  </span>
                  <span className="min-w-0 grow break-words">{name}</span>
                  <span className="text-muted">
                    <Icon name="right" />
                  </span>
                </a>
              </li>
            ))}
          </ul>
        ))}
      </nav>
    </>
  );
}
