// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useEffect, useRef } from "react";

/** Moves the focus to the page's title when another page opens. */
export function useTitleFocus(page: string): void {
  const shown = useRef(page);
  useEffect(() => {
    if (shown.current !== page) {
      shown.current = page;
      document.querySelector("h1")?.focus();
    }
  }, [page]);
}
