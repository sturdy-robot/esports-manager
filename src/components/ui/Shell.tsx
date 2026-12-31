// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { type ReactNode, useState } from "react";
import { useTitleFocus } from "../../hooks/useTitleFocus";
import { useWidthInRem } from "../../hooks/useWidthInRem";
import { BottomBar } from "./BottomBar";
import type { Place } from "./PlaceLink";
import { type PlaceGroup, Sidebar } from "./Sidebar";
import { TopBar } from "./TopBar";

// In rem, so larger text moves to the smaller layout sooner.
const SIDEBAR_FITS = 40;
const SIDEBAR_WORDS_FIT = 62;
const FIVE_WORDS_FIT = 19;

interface ShellProps {
  readonly groups: readonly PlaceGroup[];
  /** Always in view at the bottom of the sidebar. */
  readonly fixed: readonly Place[];
  /** The places of a small window. Five at most. */
  readonly compact: readonly Place[];
  /** The address of the page in use. */
  readonly current: string;
  readonly team: string;
  readonly detail: string;
  /** Icon buttons in the top bar. */
  readonly tools: ReactNode;
  /** The one button that moves the game on. */
  readonly action?: ReactNode;
  /** The page, with one `PageHeader`. */
  readonly children: ReactNode;
}

/** The bars around every page of a career. Only the page between them scrolls. */
export function Shell({
  groups,
  fixed,
  compact,
  current,
  team,
  detail,
  tools,
  action,
  children,
}: ShellProps) {
  const { element, rem, width } = useWidthInRem();
  const [isCollapsed, setCollapsed] = useState(false);
  useTitleFocus(current);
  const hasSidebar = width >= SIDEBAR_FITS;
  const hasRoomForWords = width >= SIDEBAR_WORDS_FIT;
  return (
    <div
      ref={element}
      className={`relative flex h-window short:h-auto short:min-h-window ${hasSidebar ? "" : "flex-col"}`}
    >
      <span ref={rem} aria-hidden="true" className="invisible absolute w-4" />
      {hasSidebar && (
        <Sidebar
          groups={groups}
          fixed={fixed}
          current={current}
          showWords={hasRoomForWords && !isCollapsed}
          onToggle={hasRoomForWords ? () => setCollapsed(!isCollapsed) : undefined}
        />
      )}
      <div className="flex min-h-0 min-w-0 grow flex-col">
        <TopBar team={team} detail={detail} showCrest={width >= FIVE_WORDS_FIT}>
          {tools}
          {hasSidebar && action}
        </TopBar>
        {/* A new page starts at its top. */}
        <main
          key={current}
          className={`flex min-h-0 grow flex-col gap-4 overflow-y-auto short:overflow-y-visible ${hasSidebar ? "p-6" : "p-3"}`}
        >
          {children}
        </main>
      </div>
      {!hasSidebar && (
        <div className="border-divider border-t bg-sunken">
          {action !== undefined && <div className="grid px-3 pt-2.5 pb-2">{action}</div>}
          <BottomBar places={compact} current={current} showWords={width >= FIVE_WORDS_FIT} />
        </div>
      )}
    </div>
  );
}
