// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLayoutEffect, useRef } from "react";

/** In a lower window, bars that stay would leave too little of the page. */
const LOW = 24;

/**
 * Marks the document while the window is low, for the `short:` styles. It
 * counts in rem, as large text takes as much room as a small window, and a
 * media query doesn't know the text size.
 */
export function LowWindow() {
  const window = useRef<HTMLDivElement>(null);
  useLayoutEffect(() => {
    const box = window.current;
    if (!box) {
      return;
    }
    const isLow = () => box.offsetHeight <= LOW * box.offsetWidth;
    const mark = () => document.documentElement.toggleAttribute("data-low", isLow());
    mark();
    // The mark changes the size of other elements that the page observes, so it
    // waits for the next frame.
    let frame = 0;
    const observer = new ResizeObserver(() => {
      cancelAnimationFrame(frame);
      frame = requestAnimationFrame(mark);
    });
    observer.observe(box);
    return () => {
      cancelAnimationFrame(frame);
      observer.disconnect();
    };
  }, []);
  // As high as the window, and one rem wide.
  return <div ref={window} aria-hidden="true" className="invisible fixed top-0 h-dvh w-4" />;
}
