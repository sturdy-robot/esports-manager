// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import { type ReactNode, useEffect } from "react";
import trophy from "../assets/trophy.svg";
import { focusTitle } from "../lib/focus";
import type { Theme } from "../lib/theme";
import { ThemeSwitch } from "./ThemeSwitch";
import { IconButton } from "./ui/IconButton";

export interface MenuFrameProps {
  readonly theme: Theme;
  readonly onThemeSwitch: () => void;
  readonly onLeave: () => void;
  /** A cross gives up what the user began. An arrow only goes back. */
  readonly leaveIcon: "close" | "back";
  /**
   * The name of the page, in the bar. Without one, a wide bar has the name of the
   * game, and in a small window the title moves into the bar.
   */
  readonly name?: string;
  /** The heading, such as the question of a step. It has the focus when it changes. */
  readonly title: string;
  readonly steps?: ReactNode;
  /** The buttons that move on or back. */
  readonly footer?: ReactNode;
  readonly children: ReactNode;
}

/** A page without the bars of a career. Only the middle scrolls. */
export function MenuFrame({
  theme,
  onThemeSwitch,
  onLeave,
  leaveIcon,
  name,
  title,
  steps,
  footer,
  children,
}: MenuFrameProps) {
  const { l10n } = useLocalization();
  // The first question comes after the world, so the page's own focus is too early.
  // biome-ignore lint/correctness/useExhaustiveDependencies: each new title needs it
  useEffect(focusTitle, [title]);
  return (
    <div className="flex h-window flex-col short:h-auto short:min-h-window">
      <header className="flex items-center gap-3 border-divider border-b px-3 py-3 md:px-6">
        <IconButton icon={leaveIcon} label={l10n.getString("new-leave")} onPress={onLeave} />
        <img src={trophy} alt="" className="hidden size-9 sm:block" />
        <div className="min-w-0 grow break-words font-semibold text-card">
          {name ?? (
            <>
              <p className="max-md:hidden">{l10n.getString("app-title")}</p>
              {/* The heading says the same to a screen reader. */}
              <p aria-hidden="true" className="md:hidden">
                {title}
              </p>
            </>
          )}
        </div>
        <ThemeSwitch theme={theme} onSwitch={onThemeSwitch} />
      </header>
      {/* A new step starts at its top. */}
      <main
        key={title}
        className="min-h-0 grow overflow-y-auto px-3 py-4 md:px-6 md:py-8 short:overflow-y-visible"
      >
        <div className="mx-auto flex max-w-278 flex-col gap-4 md:gap-6">
          {steps}
          <h1
            tabIndex={-1}
            className={`break-words font-semibold text-page ${name === undefined ? "max-md:sr-only" : ""}`}
          >
            {title}
          </h1>
          {children}
        </div>
      </main>
      {footer !== undefined && (
        <footer className="border-divider border-t bg-sunken px-3 py-3 md:px-6">
          <div className="mx-auto flex max-w-278 flex-wrap justify-between gap-3 *:flex-1 md:*:flex-none">
            {footer}
          </div>
        </footer>
      )}
    </div>
  );
}
