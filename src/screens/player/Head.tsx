// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import type { PlayerPage } from "../../bindings";
import { countryName } from "../../components/countries";
import { mobaRole } from "../../components/mobaRole";
import { Crest } from "../../components/ui/Crest";
import { Facts } from "../../components/ui/Facts";
import { Flag } from "../../components/ui/Flag";
import { Ovr } from "../../components/ui/Ovr";
import { PageHeader } from "../../components/ui/PageHeader";
import { PlayerPicture } from "../../components/ui/PlayerPicture";
import { Rating } from "../../components/ui/Rating";
import { RoleIcon } from "../../components/ui/RoleIcon";
import type { usePlayerPictures } from "../../hooks/usePictures";
import { languageOf } from "../../lib/languages";
import { listOf, sentence } from "../../lib/list";

interface HeadProps {
  readonly id: string;
  /** Nothing until it is there. */
  readonly player: PlayerPage | undefined;
  readonly withPictures: ReturnType<typeof usePlayerPictures>;
}

/** Who a player is. It stays above every tab. */
export function Head({ id, player, withPictures }: HeadProps) {
  const { l10n } = useLocalization();
  const [pictured] = withPictures([{ id }]);
  return (
    <div className={`grid gap-4 ${player ? "@4xl:grid-cols-[minmax(0,3fr)_minmax(0,2fr)]" : ""}`}>
      <div className="min-w-0 bg-raised px-5 py-4">
        <PageHeader
          title={player?.nickname ?? l10n.getString("squad-player")}
          picture={
            player && (
              // With very large text on a small phone, the words need its room.
              <div className="hidden @3xs:block">
                <PlayerPicture id={id} picture={pictured?.picture} size="title" />
              </div>
            )
          }
          detail={
            player && (
              <>
                {player.full_name && <p className="text-label">{player.full_name}</p>}
                <RoleIcon {...mobaRole(l10n, player.role)} />
              </>
            )
          }
        >
          {player && (
            <dl className="text-end">
              <dt className="text-label text-muted">{l10n.getString("player-ovr")}</dt>
              <dd className="text-page">
                {player.ovr.exact === undefined ? (
                  <Rating rating={player.ovr} />
                ) : (
                  <Ovr value={player.ovr.exact} />
                )}
              </dd>
            </dl>
          )}
        </PageHeader>
      </div>
      {player && <About player={player} />}
    </div>
  );
}

function About({ player: { country, languages, age, team } }: { readonly player: PlayerPage }) {
  const { l10n } = useLocalization();
  const language = languageOf(l10n);
  const names = new Intl.DisplayNames(language, { type: "language" });
  const spoken = languages.map(({ code, level }, place) => {
    const name = names.of(code) ?? code;
    // Portuguese writes them with a small letter, except at the start.
    return l10n.getString("player-language", {
      language: place === 0 ? sentence(name, language) : name,
      level,
    });
  });
  const facts = [
    {
      name: l10n.getString("player-nationality"),
      value: (
        <span className="flex items-center gap-2">
          <Flag country={country} />
          <span className="min-w-0 break-words">{countryName(l10n, country)}</span>
        </span>
      ),
    },
    { name: l10n.getString("squad-age"), value: age },
    {
      name: l10n.getString("standings-team"),
      value: team ? (
        <span className="flex items-center gap-2">
          <Crest logo={team.logo} size="text" />
          <span className="min-w-0 break-words">{team.name}</span>
        </span>
      ) : (
        l10n.getString("player-no-team")
      ),
    },
    ...(spoken.length > 0
      ? [
          {
            name: l10n.getString("player-languages"),
            value: listOf(spoken, language),
          },
        ]
      : []),
  ];
  return (
    <div className="min-w-0 bg-raised px-5 py-4">
      <Facts facts={facts} />
    </div>
  );
}
