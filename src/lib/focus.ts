// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

/** Moves the focus to the page's title, such as when what had it goes away. */
export function focusTitle(): void {
  document.querySelector("h1")?.focus();
}
