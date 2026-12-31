// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useSyncExternalStore } from "react";

function onAddressChange(notify: () => void): () => void {
  window.addEventListener("hashchange", notify);
  return () => window.removeEventListener("hashchange", notify);
}

/** The part of the address after `#`. Links to pages change it. */
export function useAddress(): string {
  return useSyncExternalStore(onAddressChange, () => window.location.hash);
}
