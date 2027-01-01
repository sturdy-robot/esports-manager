// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import type { ReactNode } from "react";
import type { MatchSide, OwnMatch } from "../../bindings";
import { ThemeSwitch } from "../../components/ThemeSwitch";
import { Crest } from "../../components/ui/Crest";
import { IconButton } from "../../components/ui/IconButton";
import { HOME, open } from "../../lib/address";
import type { Theme } from "../../lib/theme";

export interface MatchTheme {
  readonly theme: Theme;
  readonly onThemeSwitch: () => void;
}

interface MatchFrameProps extends MatchTheme {
  readonly match: OwnMatch;
  /** The user can still go back before the match starts. */
  readonly canLeave: boolean;
  /** When it is, or how it ended. */
  readonly title: string;
  readonly detail: string;
  /** What to say about each team under its name. */
  readonly about: (side: MatchSide) => ReactNode;
  readonly footer: ReactNode;
  readonly children: ReactNode;
}

/** A page of a match. It has no bars, because only the match counts now. */
export function MatchFrame({
  match: { us, them },
  canLeave,
  title,
  detail,
  about,
  footer,
  children,
  theme,
  onThemeSwitch,
}: MatchFrameProps) {
  const { l10n } = useLocalization();
  return (
    <div className="flex h-window flex-col short:h-auto short:min-h-window">
      <header className="@container border-divider border-b bg-sunken px-3 py-3 md:px-6">
        {/* With very large text in a small window, the title has its own line. */}
        <div className="flex items-center gap-3 @max-[16rem]:flex-wrap @max-[16rem]:justify-center">
          {canLeave && (
            <IconButton
              icon="back"
              label={l10n.getString("match-leave")}
              onPress={() => open(HOME)}
            />
          )}
          <Team side={us}>{about(us)}</Team>
          <div className="min-w-0 grow text-center @max-[16rem]:order-first @max-[16rem]:basis-full">
            <h1
              tabIndex={-1}
              className="mx-auto mb-1 w-fit max-w-full break-words px-2 font-semibold text-name"
            >
              <span className="sr-only">
                {l10n.getString("match-teams", { us: us.team.name, them: them.team.name })}
              </span>{" "}
              {title}
            </h1>
            <p className="break-words text-muted">{detail}</p>
          </div>
          <Team side={them} isAtEnd>
            {about(them)}
          </Team>
          <ThemeSwitch theme={theme} onSwitch={onThemeSwitch} />
        </div>
      </header>
      <main className="min-h-0 grow overflow-y-auto px-3 py-4 md:px-6 short:overflow-y-visible">
        <div className="@container mx-auto flex max-w-320 flex-col gap-4">{children}</div>
      </main>
      <footer className="flex flex-wrap items-center justify-end gap-3 border-divider border-t bg-sunken px-3 py-3 *:grow md:px-6 md:*:grow-0">
        {footer}
      </footer>
    </div>
  );
}

interface TeamProps {
  readonly side: MatchSide;
  readonly isAtEnd?: boolean;
  readonly children: ReactNode;
}

/** With little space, the logo is enough. The heading has the names. */
function Team({ side: { team }, isAtEnd = false, children }: TeamProps) {
  return (
    <div
      className={`flex min-w-0 items-center gap-3 @4xl:flex-1 ${isAtEnd ? "@4xl:flex-row-reverse @4xl:text-end" : ""}`}
    >
      <Crest logo={team.logo} />
      <div
        className={`hidden min-w-0 flex-col @4xl:flex ${isAtEnd ? "items-end *:justify-end" : ""}`}
      >
        <p className="break-words font-semibold text-name">{team.name}</p>
        {children}
      </div>
    </div>
  );
}
