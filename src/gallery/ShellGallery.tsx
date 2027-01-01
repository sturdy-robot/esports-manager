// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { LocalizationProvider, useLocalization } from "@fluent/react";
import { useState } from "react";
import type { ThemeChoice } from "../bindings";
import { ThemeSwitch } from "../components/ThemeSwitch";
import { Button } from "../components/ui/Button";
import type { IconName } from "../components/ui/icons";
import { NameTips } from "../components/ui/NameTip";
import { PageHeader } from "../components/ui/PageHeader";
import type { Place } from "../components/ui/PlaceLink";
import { Shell } from "../components/ui/Shell";
import { useAddress } from "../hooks/useAddress";
import { useLanguage } from "../hooks/useLanguage";
import { useTheme } from "../hooks/useTheme";
import { useTitleFocus } from "../hooks/useTitleFocus";
import { otherTheme } from "../lib/theme";
import { TEAM } from "../test/team";
import { galleryMessagesFor } from "./messages";

const LINKS = 12;

/** The bars with every approved place, at `#gallery/shell/home`. */
export function ShellGallery() {
  const isPseudo = new URLSearchParams(window.location.search).has("pseudo");
  const l10n = useLanguage(isPseudo ? "en-XA" : "en", galleryMessagesFor);
  return (
    <LocalizationProvider l10n={l10n}>
      <NameTips>
        <Sample />
      </NameTips>
    </LocalizationProvider>
  );
}

function Sample() {
  const { l10n } = useLocalization();
  const [choice, setChoice] = useState<ThemeChoice>("system");
  const theme = useTheme(choice);
  const address = useAddress();
  useTitleFocus(address);
  const place = (id: string, icon: IconName, name: string): Place => ({
    name,
    icon,
    href: `#gallery/shell/${id}`,
  });
  const home = place("home", "home", l10n.getString("place-home"));
  const inbox = { ...place("inbox", "inbox", l10n.getString("place-inbox")), waiting: 3 };
  const news = place("news", "news", l10n.getString("place-news"));
  const squad = place("squad", "squad", l10n.getString("place-squad"));
  const practice = place("practice", "practice-plan", l10n.getString("place-practice"));
  const matches = place("matches", "match", l10n.getString("place-matches"));
  const staff = place("staff", "staff", l10n.getString("place-staff"));
  const finances = place("finances", "finances", l10n.getString("place-finances"));
  const talent = place("talent", "talent", l10n.getString("place-talent"));
  const transfers = place("transfers", "transfers", l10n.getString("place-transfers"));
  const tournaments = place("tournaments", "tournaments", l10n.getString("place-tournaments"));
  const meta = place("meta", "meta", l10n.getString("place-meta"));
  const champions = place("champions", "champions", l10n.getString("place-champions"));
  const help = place("help", "help", l10n.getString("place-help"));
  const settings = place("settings", "settings", l10n.getString("place-settings"));
  const more = place("more", "menu", l10n.getString("place-more"));
  const groups = [
    { places: [home, inbox, news] },
    {
      title: l10n.getString("place-group-team"),
      places: [squad, practice, matches, staff, finances],
    },
    { title: l10n.getString("place-group-market"), places: [talent, transfers] },
    { title: l10n.getString("place-group-scene"), places: [tournaments, meta, champions] },
  ];
  const all = [...groups.flatMap((group) => group.places), help, settings, more];
  const title = all.find(({ href }) => href === address)?.name ?? home.name;
  return (
    <Shell
      groups={groups}
      fixed={[help, settings]}
      compact={[home, squad, practice, matches, more]}
      current={address}
      team={TEAM}
      detail={l10n.getString("gallery-shell-detail")}
      tools={<ThemeSwitch theme={theme} onSwitch={() => setChoice(otherTheme(theme))} />}
      action={
        <Button
          kind="main"
          label={l10n.getString("gallery-shell-action")}
          icon="continue"
          onPress={() => setChoice(otherTheme(theme))}
        />
      }
    >
      <PageHeader title={title} />
      {Array.from({ length: LINKS }, (_, index) => `row-${index}`).map((row) => (
        <a
          key={row}
          href="#gallery/shell/news"
          className="inline-flex min-h-20 shrink-0 items-center bg-raised px-5 text-link"
        >
          {l10n.getString("gallery-shell-link")}
        </a>
      ))}
    </Shell>
  );
}
