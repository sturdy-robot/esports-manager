// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import type { Approach, Inbox, Message, NotMoved } from "../bindings";
import { rival } from "./tournaments";

/** A player who lost again, on the last day to answer. */
const PAVIO: Message = {
  number: 3,
  player: {
    id: "player:pavio",
    nickname: "Pavio",
    role: { id: "role:mid", name: "Mid" },
    morale: "low",
    trust: "some",
    known: ["hot-headed", "hard-working"],
  },
  topic: "losing-streak",
  wording: 1,
  rival: rival("team:garoa"),
  asked: "2027-02-08",
  last_day: "2027-02-10",
  is_last_day: true,
};

const TIJOLO: Message = {
  ...PAVIO,
  number: 4,
  player: { ...PAVIO.player, id: "player:tijolo", nickname: "Tijolo", morale: "high", known: [] },
  topic: "surprise-win",
  rival: rival("team:boitatá"),
};

/** Another day to answer. */
const PIPA: Message = {
  ...TIJOLO,
  number: 5,
  player: { ...TIJOLO.player, id: "player:pipa", nickname: "Pipa", trust: "full", known: ["calm"] },
  wording: 2,
  asked: "2027-02-10",
  last_day: "2027-02-12",
  is_last_day: false,
};

const OVER: readonly Message[] = [
  {
    ...PAVIO,
    number: 2,
    topic: "surprise-win",
    ending: { day: "2027-01-30", approach: "listen", outcome: "good" },
  },
  {
    ...TIJOLO,
    number: 1,
    topic: "losing-streak",
    ending: { day: "2027-01-20", approach: null, outcome: "ignored" },
  },
];

/** The user talked to Pavio below an article. */
const TALKED: Message = {
  ...PAVIO,
  number: 4,
  topic: "hurt-by-rival",
  ending: { day: "2027-02-01", approach: "encourage", outcome: "good" },
};

/** The inboxes that a page asks for in its address, such as `/?inbox=due`. */
const INBOXES: Readonly<Record<string, readonly Message[]>> = {
  one: [PIPA],
  due: [PAVIO],
  many: [PAVIO, TIJOLO, PIPA],
  unsaved: [PAVIO],
  soon: [],
};

/** What each way to answer does to anybody here. */
const OUTCOMES = {
  listen: "great",
  encourage: "good",
  "be-direct": "cold",
  "demand-more": "bad",
} as const satisfies Record<Approach, string>;

/** The user's messages in the stand-in career. */
export class InboxStandIn {
  private open: readonly Message[];
  private over: readonly Message[];
  /** The first answer fails. */
  private problem: NotMoved | undefined;
  /** Someone asks for a talk when time moves. */
  private isSoon: boolean;

  constructor(private readonly wanted: string | null) {
    this.open = INBOXES[wanted ?? ""] ?? [];
    this.over = wanted === "many" ? OVER : wanted === "talked" ? [TALKED] : [];
    this.problem = wanted === "unsaved" ? "full" : undefined;
    this.isSoon = wanted === "soon";
  }

  list(): Inbox {
    if (this.wanted === "broken") {
      throw new Error("the inbox is broken");
    }
    return { open: [...this.open], over: [...this.over] };
  }

  answer(number: number, approach: Approach): null {
    const { problem } = this;
    this.problem = undefined;
    if (problem) {
      throw problem;
    }
    this.end(number, approach);
    return null;
  }

  /** Time moves only when the user answered or left every message of today. */
  goOn(left: readonly number[], move: () => null): null {
    if (this.open.some((message) => message.is_last_day && !left.includes(message.number))) {
      return null;
    }
    move();
    for (const number of left) {
      this.end(number, null);
    }
    if (this.isSoon) {
      this.isSoon = false;
      this.open = [PIPA];
    }
    return null;
  }

  private end(number: number, approach: Approach | null): void {
    const message = this.open.find((one) => one.number === number);
    if (!message) {
      return;
    }
    const outcome = approach ? OUTCOMES[approach] : "ignored";
    const ending = { day: "2027-02-10", approach, outcome } as const;
    this.open = this.open.filter((one) => one !== message);
    this.over = [{ ...message, ending }, ...this.over];
  }
}
