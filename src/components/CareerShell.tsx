// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import type { ReactNode } from "react";
import type { Career } from "../bindings";
import { TOURNAMENTS } from "../lib/address";
import { gameDay } from "../lib/dates";
import type { Theme } from "../lib/theme";
import { ThemeSwitch } from "./ThemeSwitch";
import type { Place } from "./ui/PlaceLink";
import { Shell } from "./ui/Shell";

interface CareerShellProps {
  readonly career: Career;
  readonly address: string;
  readonly theme: Theme;
  readonly onThemeSwitch: () => void;
  readonly children: ReactNode;
}

/** The bars of a career. A place is here once it has a page. */
export function CareerShell({ career, address, theme, onThemeSwitch, children }: CareerShellProps) {
  const { l10n } = useLocalization();
  const squad: Place = { name: l10n.getString("place-squad"), icon: "squad", href: "#/squad" };
  const tournaments: Place = {
    name: l10n.getString("place-tournaments"),
    icon: "tournaments",
    href: TOURNAMENTS,
  };
  const settings: Place = {
    name: l10n.getString("place-settings"),
    icon: "settings",
    href: "#/settings",
  };
  return (
    <Shell
      groups={[
        { title: l10n.getString("place-group-team"), places: [squad] },
        { title: l10n.getString("place-group-scene"), places: [tournaments] },
      ]}
      fixed={[settings]}
      compact={[squad, tournaments, settings]}
      current={address}
      team={career.team}
      detail={l10n.getString("career-today", { day: gameDay(career.today) })}
      tools={<ThemeSwitch theme={theme} onSwitch={onThemeSwitch} />}
    >
      {children}
    </Shell>
  );
}
