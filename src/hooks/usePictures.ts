// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useQuery } from "@tanstack/react-query";
import { commands } from "../bindings";
import { MATCHES, NEWS_ARTICLES, PLAYERS } from "../lib/careerQueries";

/** The address of each picture, by the player's id. */
type Pictures = Readonly<Record<string, string>>;

/** Puts each player's picture in the player, once the pictures are there. */
type WithPictures = <Player extends { readonly id: string }>(
  players: readonly Player[],
) => readonly (Player & { readonly picture: string | null | undefined })[];

/** A page is worth showing without its pictures, so an error only means none. */
function join(pictures: Pictures | null | undefined, isPending: boolean): WithPictures {
  return (players) =>
    players.map((player) => ({
      ...player,
      picture: isPending ? undefined : (pictures?.[player.id] ?? null),
    }));
}

/** The pictures of the user's own players. */
export function useSquadPictures(): WithPictures {
  const { data, isPending } = useQuery({
    // Under the squad, so a new career forgets both.
    queryKey: ["squad", "pictures"],
    queryFn: () => commands.getSquadPictures(),
  });
  return join(data, isPending);
}

/** The pictures of the players that the user's team meets today. */
export function useRivalPictures(): WithPictures {
  const { data, isPending } = useQuery({
    queryKey: [MATCHES, "pictures"],
    queryFn: () => commands.getRivalPictures(),
  });
  return join(data, isPending);
}

/** The pictures of the players that an article can name. */
export function useArticlePictures(number: number): WithPictures {
  const { data, isPending } = useQuery({
    queryKey: [NEWS_ARTICLES, "pictures", number],
    queryFn: () => commands.getArticlePictures(number),
  });
  return join(data, isPending);
}

/** The pictures of a player and their teammates. */
export function usePlayerPictures(id: string): WithPictures {
  const { data, isPending } = useQuery({
    queryKey: [PLAYERS, "pictures", id],
    queryFn: () => commands.getPlayerPictures(id),
  });
  return join(data, isPending);
}

/** The pictures of a team in New Game. */
export function useOfferedPictures(team: string): WithPictures {
  const { data, isPending } = useQuery({
    queryKey: ["offer", "pictures", team],
    queryFn: () => commands.getOfferedPictures(team),
    gcTime: 0,
  });
  return join(data, isPending);
}
