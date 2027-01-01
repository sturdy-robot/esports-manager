// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { Dialog as Radix } from "radix-ui";
import { type ReactNode, useState } from "react";
import { focusTitle } from "../../lib/focus";

interface QuestionProps {
  readonly title: string;
  /** What the answer means. */
  readonly help: string;
  /** Something is lost for good, so screen readers announce it at once. */
  readonly isWarning?: boolean;
  readonly onClose: () => void;
  /** What the user fills in, if anything. */
  readonly children?: ReactNode;
  /** The safe answer comes first, because it gets the focus. */
  readonly footer: ReactNode;
}

/**
 * A short question over the page. In a small window it is at the bottom, near
 * the thumb. Mount it to open it. Escape closes it.
 */
export function Question({
  title,
  help,
  isWarning = false,
  onClose,
  children,
  footer,
}: QuestionProps) {
  const [opener] = useState(() => document.activeElement);

  /** What opened the question can be gone, such as with the last save. */
  function focusBack(): void {
    if (opener instanceof HTMLElement && opener.isConnected) {
      opener.focus();
    } else {
      focusTitle();
    }
  }

  return (
    <Radix.Root open onOpenChange={onClose}>
      <Radix.Portal>
        <Radix.Overlay className="fixed inset-0 z-10 bg-base-surface/85" />
        <Radix.Content
          role={isWarning ? "alertdialog" : "dialog"}
          onCloseAutoFocus={focusBack}
          onPointerDownOutside={(event) => event.preventDefault()}
          className="fixed inset-x-0 bottom-0 z-10 flex max-h-dvh flex-col gap-4 overflow-y-auto border-control border-t bg-raised p-6 md:inset-0 md:m-auto md:h-fit md:w-[calc(100%-4rem)] md:max-w-130 md:border"
        >
          <Radix.Title className="break-words font-semibold text-section">{title}</Radix.Title>
          {children}
          <Radix.Description className={`break-words ${children ? "text-muted" : ""}`}>
            {help}
          </Radix.Description>
          <footer className="flex flex-wrap justify-end gap-3 max-md:*:flex-1">{footer}</footer>
        </Radix.Content>
      </Radix.Portal>
    </Radix.Root>
  );
}
