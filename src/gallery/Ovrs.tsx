// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { OvrLookSetting } from "../components/OvrLookSetting";
import type { OvrLook } from "../components/ui/Ovr";
import { Ovr } from "../components/ui/Ovr";

interface OvrsProps {
  readonly look: OvrLook;
  readonly onLookChange: (look: OvrLook) => void;
}

/** Each colour of the OVR, in the look the user chose. */
export function Ovrs({ look, onLookChange }: OvrsProps) {
  return (
    <>
      <div className="basis-full">
        <OvrLookSetting look={look} onChange={onLookChange} />
      </div>
      {[94, 86, 74, 66, 55].map((value) => (
        <Ovr key={value} value={value} />
      ))}
    </>
  );
}
