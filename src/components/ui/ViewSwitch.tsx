// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import { SegmentedChoice } from "./SegmentedChoice";

export type View = "list" | "cards";

interface ViewSwitchProps {
  readonly view: View;
  readonly onChange: (view: View) => void;
}

/** Shows the same people as a list or as cards. */
export function ViewSwitch({ view, onChange }: ViewSwitchProps) {
  const { l10n } = useLocalization();
  return (
    <SegmentedChoice
      words={{ "aria-label": l10n.getString("view-label") }}
      value={view}
      onChange={onChange}
      options={[
        { value: "list", label: l10n.getString("view-list"), icon: "list" },
        { value: "cards", label: l10n.getString("view-cards"), icon: "cards" },
      ]}
    />
  );
}
