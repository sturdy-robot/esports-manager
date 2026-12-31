// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import type { OvrLook } from "../bindings";
import { SegmentedChoice } from "./ui/SegmentedChoice";
import { Setting } from "./ui/Setting";

interface OvrLookSettingProps {
  readonly look: OvrLook;
  readonly onChange: (look: OvrLook) => void;
}

/** How every OVR shows its colour. */
export function OvrLookSetting({ look, onChange }: OvrLookSettingProps) {
  const { l10n } = useLocalization();
  return (
    <Setting name={l10n.getString("ovr-look")} help={l10n.getString("ovr-look-help")}>
      {(words) => (
        <SegmentedChoice
          words={words}
          value={look}
          onChange={onChange}
          options={[
            { value: "numbers", label: l10n.getString("ovr-look-numbers") },
            { value: "tiles", label: l10n.getString("ovr-look-tiles") },
          ]}
        />
      )}
    </Setting>
  );
}
