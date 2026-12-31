// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { type MouseEvent, type PointerEvent, useEffect, useRef, useState } from "react";

const LONG_PRESS_MS = 500;

/**
 * Lets a finger read an icon's name: holding it opens the name and doesn't
 * press it. A picture that can't be pressed has no `onPress`. A mouse or keyboard opens the name through `setOpen`.
 */
export function useLongPress(onPress?: () => void) {
  const [isOpen, setOpen] = useState(false);
  const timer = useRef<number>(undefined);
  const wasHeld = useRef(false);

  const stop = () => window.clearTimeout(timer.current);
  useEffect(() => () => window.clearTimeout(timer.current), []);

  const start = (event: PointerEvent) => {
    wasHeld.current = false;
    if (event.pointerType === "touch") {
      timer.current = window.setTimeout(() => {
        wasHeld.current = true;
        setOpen(true);
      }, LONG_PRESS_MS);
    }
  };
  const release = (event: MouseEvent) => {
    if (wasHeld.current) {
      // Keeps the name open, and the button unpressed.
      event.preventDefault();
      wasHeld.current = false;
      return;
    }
    onPress?.();
  };

  return {
    isOpen,
    setOpen,
    touch: {
      onPointerDown: start,
      onPointerUp: stop,
      onPointerLeave: stop,
      onPointerCancel: stop,
      onContextMenu: (event: MouseEvent) => event.preventDefault(),
      onClick: release,
    },
  };
}
