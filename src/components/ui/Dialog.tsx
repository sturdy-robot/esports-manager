// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { Dialog as Radix } from "radix-ui";
import { type ReactNode, useState } from "react";
import { IconButton } from "./IconButton";

interface DialogProps {
  readonly title: string;
  /** The name of the cross, which only a small window has. */
  readonly closeLabel: string;
  readonly onClose: () => void;
  /** In a wide window, one of them closes the dialog. */
  readonly footer: ReactNode;
  readonly children: ReactNode;
}

/**
 * A decision that must be finished, over the page. It fills a small window.
 * Mount it to open it. Escape closes it.
 */
export function Dialog({ title, closeLabel, onClose, footer, children }: DialogProps) {
  const [opener] = useState(() => document.activeElement);
  return (
    <Radix.Root open onOpenChange={onClose}>
      <Radix.Portal>
        <Radix.Overlay className="fixed inset-0 z-10 bg-base-surface/85" />
        <Radix.Content
          aria-describedby={undefined}
          // Radix only knows the way back to its own kind of button.
          onCloseAutoFocus={() => opener instanceof HTMLElement && opener.focus()}
          // Pressing outside would lose what the user did here.
          onPointerDownOutside={(event) => event.preventDefault()}
          className="fixed inset-0 z-10 m-auto flex flex-col bg-raised md:h-fit md:max-h-[calc(100dvh-4rem)] md:w-[calc(100%-4rem)] md:max-w-200 md:border md:border-control short:overflow-y-auto"
        >
          <header className="flex items-center gap-3 border-divider border-b p-3 md:border-b-0 md:px-6 md:pt-6 md:pb-0">
            <span className="md:hidden">
              <IconButton icon="close" label={closeLabel} onPress={onClose} />
            </span>
            <Radix.Title className="min-w-0 break-words font-semibold text-section">
              {title}
            </Radix.Title>
          </header>
          <div className="min-h-0 grow overflow-y-auto p-3 md:px-6 md:py-4 short:shrink-0 short:overflow-y-visible">
            {children}
          </div>
          <footer className="flex flex-wrap justify-end gap-3 border-divider border-t p-3 max-md:*:flex-1 md:mx-6 md:px-0 md:py-4">
            {footer}
          </footer>
        </Radix.Content>
      </Radix.Portal>
    </Radix.Root>
  );
}
