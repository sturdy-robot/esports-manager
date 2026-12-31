// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import type { BrokenSettings, NotSaved } from "../bindings";
import { focusTitle } from "../lib/focus";
import { Banner } from "./ui/Banner";

interface SettingsNoticeProps {
  readonly notSaved: NotSaved | null;
  readonly broken: BrokenSettings | null;
  readonly onSaveAgain: () => void;
  readonly onRead: () => void;
}

/** What went wrong with the settings file. A failed save is the more urgent one. */
export function SettingsNotice({ notSaved, broken, onSaveAgain, onRead }: SettingsNoticeProps) {
  const { l10n } = useLocalization();
  // The button goes away with the message, so the focus needs another place.
  const leaveAfter = (act: () => void) => () => {
    act();
    focusTitle();
  };
  if (notSaved) {
    return (
      <Banner
        kind="error"
        title={l10n.getString("settings-not-saved")}
        help={
          notSaved === "full"
            ? l10n.getString("settings-disk-full")
            : l10n.getString("settings-refused")
        }
        action={{
          label: l10n.getString("state-retry"),
          icon: "retry",
          onPress: leaveAfter(onSaveAgain),
        }}
      />
    );
  }
  return (
    broken && (
      <Banner
        kind="warning"
        title={l10n.getString("settings-broken")}
        help={l10n.getString("settings-broken-help", { file: broken.kept_as })}
        action={{
          label: l10n.getString("settings-broken-read"),
          icon: "done",
          onPress: leaveAfter(onRead),
        }}
      />
    )
  );
}
