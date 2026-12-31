// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { getCurrentWindow } from "@tauri-apps/api/window";

/** Closes the game's only window, which ends the game. */
export function quit(): Promise<void> {
  return getCurrentWindow().close();
}
