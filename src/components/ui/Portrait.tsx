// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { type SyntheticEvent, useState } from "react";
import { shrink } from "./shrink";

interface PortraitProps {
  readonly src: string;
  /** The size on the screen, such as `size-7`. */
  readonly size: string;
  readonly onError?: () => void;
}

/** A square picture of a person that is sharp at every size, always beside words. */
export function Portrait({ src, size, onError }: PortraitProps) {
  const [small, setSmall] = useState<{ readonly of: string; readonly src: string }>();
  const fit = (event: SyntheticEvent<HTMLImageElement>) => {
    const shrunk = shrink(event.currentTarget);
    if (shrunk !== undefined) {
      setSmall({ of: src, src: shrunk });
    }
  };
  return (
    <img
      alt=""
      src={small?.of === src ? small.src : src}
      onLoad={fit}
      onError={onError}
      className={`shrink-0 object-cover ${size}`}
    />
  );
}
