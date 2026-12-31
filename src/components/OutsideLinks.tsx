// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import { useMutation } from "@tanstack/react-query";
import { commands, type NoBrowser, type Page } from "../bindings";
import { Banner } from "./ui/Banner";
import { IconButton } from "./ui/IconButton";

/** The places outside the game, in a corner of the main menu. */
export function OutsideLinks() {
  const { l10n } = useLocalization();
  const browser = useMutation<null, NoBrowser, Page>({
    mutationFn: (page) => commands.openPage(page),
  });
  const openGithub = () => browser.mutate("github");
  return (
    <>
      {browser.error && (
        <div className="basis-full">
          <Banner
            kind="error"
            title={l10n.getString("menu-no-browser")}
            help={l10n.getString("menu-no-browser-help", { address: browser.error.address })}
            action={{ label: l10n.getString("state-retry"), icon: "retry", onPress: openGithub }}
          />
        </div>
      )}
      <ul className="flex gap-1">
        <li>
          <IconButton icon="github" label={l10n.getString("menu-github")} onPress={openGithub} />
        </li>
        <li>
          <IconButton isUnavailable icon="discord" label={l10n.getString("menu-discord-soon")} />
        </li>
        <li>
          <IconButton isUnavailable icon="report" label={l10n.getString("menu-report-soon")} />
        </li>
      </ul>
    </>
  );
}
