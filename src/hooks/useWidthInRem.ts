// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLayoutEffect, useRef, useState } from "react";

/**
 * How many rem fit in an element. Larger text makes the number smaller, so it
 * switches to a smaller layout sooner (docs/design/README.md). `rem` goes on an
 * element that is one rem wide.
 */
export function useWidthInRem() {
  const element = useRef<HTMLDivElement>(null);
  const rem = useRef<HTMLSpanElement>(null);
  const [width, setWidth] = useState(0);

  useLayoutEffect(() => {
    const [box, unit] = [element.current, rem.current];
    if (!box || !unit) {
      return;
    }
    const measure = () => setWidth(box.offsetWidth / unit.offsetWidth);
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(box);
    observer.observe(unit);
    return () => observer.disconnect();
  }, []);

  return { element, rem, width };
}
