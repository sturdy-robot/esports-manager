// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useEffect, useRef } from "react";
import { focusTitle } from "../lib/focus";

/** Moves the focus to the page's title when another page opens. */
export function useTitleFocus(page: string): void {
  const shown = useRef(page);
  useEffect(() => {
    if (shown.current !== page) {
      shown.current = page;
      focusTitle();
    }
  }, [page]);
}
