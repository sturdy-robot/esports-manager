// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

/** The five colours of a player's OVR: 90 and up, the 80s, the 70s, the 60s, and below. */
export type OvrStep = "90" | "80" | "70" | "60" | "low";

export function ovrStep(ovr: number): OvrStep {
  if (ovr >= 90) {
    return "90";
  }
  if (ovr >= 80) {
    return "80";
  }
  if (ovr >= 70) {
    return "70";
  }
  return ovr >= 60 ? "60" : "low";
}
