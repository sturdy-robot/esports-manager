// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import type { Approach, ArticleAside, NextMeeting, NotMoved, Stand } from "../bindings";

const PAVIO = { id: "player:pavio", nickname: "Pavio" };

/** The article in which Brasa provokes Pavio. */
export const TAUNT = 11;
/** One in which Pavio provokes Brasa. */
const OWN_TAUNT = 13;
/** One in which Brasa provokes the whole team. */
const TEAM_TAUNT = 15;

const TARGET = {
  player: PAVIO,
  rival: "Brasa",
  reaction: "motivated",
  wording: 2,
  talk: "ready",
} as const;

/** What comes below the articles of the stand-in career. */
export class AsideStandIn {
  private readonly asides: Map<number, ArticleAside>;
  /** The first answer fails. */
  private problem: NotMoved | undefined;

  constructor(wanted: string | null) {
    // After a win, nobody knows when the two teams meet again.
    const next: NextMeeting =
      wanted === "after-win"
        ? "perhaps"
        : wanted === "split-over"
          ? "not_this_split"
          : { on: "2027-02-13" };
    const target = {
      ...TARGET,
      next,
      reaction: wanted === "hurt" ? "hurt" : "motivated",
      talk: wanted === "tired" ? "none_left" : "ready",
    } as const;
    this.problem = wanted === "unsaved" ? "full" : undefined;
    this.asides = new Map<number, ArticleAside>([
      [TAUNT, { target }],
      [TEAM_TAUNT, { target: { ...TARGET, next, player: null } }],
      [
        OWN_TAUNT,
        {
          talker: {
            player: PAVIO,
            rivals: { id: "team:boitata", name: "Boitatá", logo: null },
            next,
            will_want_revenge: true,
            wording: 1,
            quiet_days: 28,
            stand: null,
          },
        },
      ],
    ]);
  }

  of(number: number): ArticleAside | null {
    return this.asides.get(number) ?? null;
  }

  talk(number: number, approach: Approach): null {
    this.save();
    const target = this.of(number)?.target;
    if (target) {
      const talk = { over: { approach, outcome: "good" } } as const;
      this.asides.set(number, { target: { ...target, talk } });
    }
    return null;
  }

  stand(number: number, stand: Stand): null {
    this.save();
    const talker = this.of(number)?.talker;
    if (talker) {
      this.asides.set(number, { talker: { ...talker, stand } });
    }
    return null;
  }

  private save(): void {
    const { problem } = this;
    this.problem = undefined;
    if (problem) {
      throw problem;
    }
  }
}
