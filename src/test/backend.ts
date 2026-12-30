// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { mockIPC } from "@tauri-apps/api/mocks";
import type { About } from "../bindings";

const about: About = { version: "1.2.3" };

/** Stands in for the Rust side in browser tests. */
export function answerCommands(): void {
  mockIPC((command) => {
    if (command === "get_about") {
      return about;
    }
    throw new Error(`no answer for ${command}`);
  });
}
