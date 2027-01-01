// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useState } from "react";
import type { Message } from "../bindings";
import { INBOX, isIn, messageAddress, open } from "../lib/address";
import { useGoOn } from "./useTime";

/**
 * What Continue does. With messages on their last day, it first shows them,
 * then asks once, and only then moves time (docs/specs/news.md).
 */
export function useContinue(today: string, address: string, messages: readonly Message[]) {
  const goOn = useGoOn();
  const due = messages.filter(({ is_last_day }) => is_last_day);
  const [shownOn, setShownOn] = useState<string>();
  const [isAsking, setAsking] = useState(false);
  const [first] = due;

  function show(): void {
    setAsking(false);
    setShownOn(today);
    if (first) {
      open(messageAddress(first.number));
    }
  }

  function press(): void {
    if (!first) {
      goOn.mutate([]);
    } else if (shownOn === today || isIn(INBOX, address)) {
      setAsking(true);
    } else {
      show();
    }
  }

  function leave(): void {
    setAsking(false);
    goOn.mutate(due.map(({ number }) => number));
  }

  return {
    goOn,
    due,
    isAsking: isAsking && due.length > 0,
    press,
    show,
    leave,
    stop: () => setAsking(false),
  };
}
