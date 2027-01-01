// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useEffect, useRef } from "react";
import { Button } from "../../components/ui/Button";
import type { IconName } from "../../components/ui/icons";

interface SwapButtonProps {
  readonly label: string;
  readonly icon: IconName;
  /** Whether it takes the focus when it appears. */
  readonly takesFocus: boolean;
  readonly onPress: () => void;
}

/** Shows something else in the same place, where the other button gets the focus. */
export function SwapButton({ takesFocus, ...button }: SwapButtonProps) {
  const element = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (takesFocus) {
      element.current?.querySelector("button")?.focus();
    }
  }, [takesFocus]);
  return (
    <div ref={element} className="self-start">
      <Button {...button} kind="quiet" />
    </div>
  );
}
