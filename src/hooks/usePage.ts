// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useState } from "react";
import { useTitleFocus } from "./useTitleFocus";

/** The page in use. Opening one moves the focus to its title. */
export function usePage<Page extends string>(first: Page) {
  const [page, openPage] = useState(first);
  useTitleFocus(page);
  return { page, openPage };
}
