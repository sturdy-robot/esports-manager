// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import type { ReactNode } from "react";
import type { TeamSummary } from "../../bindings";
import { Crest } from "./Crest";

interface TopBarProps {
  readonly team: Pick<TeamSummary, "name" | "logo">;
  /** One fact about now, such as the date. */
  readonly detail: string;
  /** With very large text, the name says enough. */
  readonly showCrest: boolean;
  /** Icon buttons, and the main button when the window is wide. */
  readonly children: ReactNode;
}

/** The user's team, and what works on every page. */
export function TopBar({ team, detail, showCrest, children }: TopBarProps) {
  return (
    <header className="flex flex-wrap items-center gap-x-4 gap-y-2 border-divider border-b px-4 py-3 md:px-6">
      {showCrest && <Crest logo={team.logo} />}
      <div className="min-w-0 grow basis-24">
        <p className="break-words font-semibold text-card">{team.name}</p>
        <p className="break-words text-muted first-letter:uppercase">{detail}</p>
      </div>
      <div className="ms-auto flex items-center gap-4">{children}</div>
    </header>
  );
}
