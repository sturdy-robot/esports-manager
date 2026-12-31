// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useEffect, useRef, useState } from "react";

/** The page in use. Opening one moves the focus to its title. */
export function usePage<Page extends string>(first: Page) {
  const [page, setPage] = useState(first);
  const shown = useRef(first);

  useEffect(() => {
    if (shown.current !== page) {
      shown.current = page;
      document.querySelector("h1")?.focus();
    }
  }, [page]);

  return { page, openPage: setPage };
}
