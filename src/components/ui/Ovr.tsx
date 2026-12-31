// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { createContext, use } from "react";
import type { OvrLook } from "../../bindings";
import { type OvrStep, ovrStep } from "../../lib/ovr";

/** The user's choice in the settings (docs/specs/settings.md). */
export const OvrLookContext = createContext<OvrLook>("numbers");

const LOOKS: Record<OvrLook, Record<OvrStep, string>> = {
  numbers: {
    "90": "text-ovr-90",
    "80": "text-ovr-80",
    "70": "text-ovr-70",
    "60": "text-ovr-60",
    low: "text-ovr-low",
  },
  // The colours of morale, from very high to very low.
  tiles: {
    "90": "bg-morale-very-high",
    "80": "bg-morale-high",
    "70": "bg-morale-okay",
    "60": "bg-morale-low",
    low: "bg-morale-very-low",
  },
};

/** A player's OVR, in the size of the text around it. */
export function Ovr({ value }: { readonly value: number }) {
  const look = use(OvrLookContext);
  const tile = look === "tiles" ? "inline-block px-1.5 text-on-morale" : "";
  return <span className={`font-semibold ${tile} ${LOOKS[look][ovrStep(value)]}`}>{value}</span>;
}
