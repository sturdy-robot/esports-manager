// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

/**
 * Moves the focus to the page's title, such as when what had it goes away. On a
 * page beside its list, the title is what the user opened there.
 */
export function focusTitle(): void {
  const opened = document.querySelector<HTMLElement>("[data-opened]");
  (opened ?? document.querySelector("h1"))?.focus();
}

/** Moves the focus to a tab, when something else opened it. */
export function focusTab(value: string): void {
  document.querySelector<HTMLElement>(`[role=tab][data-tab="${value}"]`)?.focus();
}
