// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import type { Choices, Offer, RegionOffer, TeamOffer } from "../../bindings";

/** What the user must answer, because no answer fits everyone. */
type Unanswered = "country" | "pronouns";

/** What the user has chosen so far. */
export type Draft = Omit<Choices, Unanswered> & {
  readonly [Key in Unanswered]: Choices[Key] | undefined;
} & {
  /** The address of the user's own picture. It stays when they pick another. */
  readonly ownPicture: string | undefined;
};

/** What starts a career, or nothing while an answer is missing. */
export function choicesOf({
  ownPicture: _,
  country,
  pronouns,
  ...rest
}: Draft): Choices | undefined {
  const isAnswered = country !== undefined && pronouns !== undefined;
  return isAnswered ? { ...rest, country, pronouns } : undefined;
}

/** The first of everything, so the user can go on without changing it. */
export function firstDraft(offer: Offer): Draft {
  return {
    name: "",
    pronouns: undefined,
    country: undefined,
    picture: { drawn: offer.pictures[0] ?? "" },
    ownPicture: undefined,
    background: offer.backgrounds[0]?.id ?? "",
    team: offer.regions[0]?.teams[0]?.team.id ?? "",
    start: "season",
  };
}

interface TeamAndRegion {
  readonly region: RegionOffer;
  readonly team: TeamOffer;
}

export function findTeam(offer: Offer, id: string): TeamAndRegion | undefined {
  for (const region of offer.regions) {
    const team = region.teams.find((one) => one.team.id === id);
    if (team) {
      return { region, team };
    }
  }
  return undefined;
}

export type NameProblem = "empty" | "long";

export function nameProblem(name: string, longest: number): NameProblem | undefined {
  // The count is in whole letters, as in Rust.
  const length = [...name.trim()].length;
  if (length === 0) {
    return "empty";
  }
  return length > longest ? "long" : undefined;
}
