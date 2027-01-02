// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { mockIPC, mockWindows } from "@tauri-apps/api/mocks";
import type {
  About,
  Approach,
  BadPhoto,
  Career,
  Choices,
  MoraleStep,
  NoBrowser,
  NotSaved,
  NotStarted,
  Offer,
  Part,
  Photo,
  RoleSummary,
  SettingsAtStart,
  Squad,
  SquadPlayer,
  Stand,
} from "../bindings";
import { AsideStandIn } from "./asides";
import { InboxStandIn } from "./inbox";
import { answerArticle, answerArticles } from "./news";
import { OFFER } from "./offer";
import { largePicture, PICTURE, photo } from "./picture";
import { answerPlayer } from "./player";
import { SavesStandIn } from "./saves";
import { TimeStandIn } from "./time";
import { answerTournament, answerTournaments } from "./tournaments";

const about: About = { version: "1.2.3" };

function player(
  nickname: string,
  role: RoleSummary,
  numbers: { readonly age: number; readonly ovr: number },
  morale: MoraleStep,
): SquadPlayer {
  // An id has no accents.
  const name = nickname
    .toLowerCase()
    .normalize("NFD")
    .replace(/\p{Mark}/gu, "");
  return { id: `player:${name}`, nickname, role, ...numbers, morale };
}

const MID = { id: "role:mid", name: "Mid" };

const squad: Squad = {
  starters: [
    player("Tijolo", { id: "role:top", name: "Top" }, { age: 24, ovr: 78 }, "high"),
    player("Pavio", MID, { age: 20, ovr: 91 }, "very-low"),
    player("Pipa", { id: "role:roamer", name: "Roamer" }, { age: 21, ovr: 66 }, "okay"),
  ],
  substitutes: [player("Faísca", MID, { age: 17, ovr: 55 }, "very-high")],
  average_age: 20.5,
};

/** A page asks for another answer in its address, such as `/?squad=none`. */
const wanted = (what: string) => new URLSearchParams(window.location.search).get(what);

const time = new TimeStandIn(wanted("day"), wanted("move"));
const inbox = new InboxStandIn(wanted("inbox"));
const asides = new AsideStandIn(wanted("aside"));

function answerCareer(): Career | null {
  switch (wanted("career")) {
    case "none":
      return isStarted ? time.career() : null;
    case "broken":
      throw new Error("the save is broken");
    case "free-agent":
      return { ...time.career(), league: null };
    default:
      return time.career();
  }
}

/** A career that a test starts is the one in progress until the page reloads. */
let isStarted = false;
/** With `/?start=full`, the disk has no space until the second try. */
let isStartFull = wanted("start") === "full";

function answerOffer(): Offer {
  if (wanted("offer") === "broken") {
    throw new Error("the world is broken");
  }
  return OFFER;
}

function answerStart(args: unknown): null {
  if (isStartFull) {
    isStartFull = false;
    const reason: NotStarted = "full";
    throw reason;
  }
  isStarted = true;
  sessionStorage.setItem("started", JSON.stringify((args as { choices: Choices }).choices));
  return null;
}

function answerSquad(): Squad | null {
  switch (wanted("squad")) {
    case "none":
      return null;
    case "empty":
      return { ...squad, starters: [], substitutes: [], average_age: null };
    case "broken":
      throw new Error("the squad is broken");
    default:
      return squad;
  }
}

/**
 * One player has a picture. With `/?pictures=damaged`, its file is
 * broken, and with `/?pictures=large`, it has far more pixels than a list shows.
 */
function answerPictures(): Readonly<Record<string, string>> {
  switch (wanted("pictures")) {
    case "broken":
      throw new Error("the pictures are broken");
    case "large":
      return { "player:pavio": largePicture() };
    case "damaged":
      return { "player:pavio": "data:image/png;base64,aGk=" };
    default:
      return { "player:pavio": PICTURE };
  }
}

function answerSettings(): SettingsAtStart {
  const broken = wanted("settings") === "broken" ? { kept_as: "settings.broken.ron" } : null;
  return { settings: { language: null, theme: "system", ovr_look: "numbers" }, broken };
}

/** The file of a test says in words which photo it is. */
function answerOpenPhoto(args: unknown): Photo {
  const refuse = (reason: BadPhoto): never => {
    throw reason;
  };
  const landscape = { preview: photo(960, 720), width: 4000, height: 3000 };
  switch (atob((args as { file: string }).file)) {
    case "a small photo":
      return { preview: photo(200, 200), width: 200, height: 200, least: 128, is_small: true };
    case "a tall photo":
      return { preview: photo(480, 960), width: 1000, height: 2000, least: 128, is_small: false };
    case "a tiny photo":
      return refuse({ small: { least: 128 } });
    case "a huge photo":
      return refuse({ large: { most: 50 } });
    case "half a photo":
      return refuse("damaged");
    case "a photo":
      return { ...landscape, least: 128, is_small: false };
    default:
      return refuse("unknown");
  }
}

function answerCutPhoto(args: unknown): string {
  sessionStorage.setItem("cut", JSON.stringify((args as { part: Part }).part));
  return PICTURE;
}

/** With `/?settings=full`, the disk has no space until the second try. */
let isFull = wanted("settings") === "full";

function answerSave(): null {
  if (isFull) {
    isFull = false;
    const reason: NotSaved = "full";
    throw reason;
  }
  return null;
}

/** Keeps what the game asked the system to do, for a test to read. */
function note(what: string, args: unknown, field: string): void {
  sessionStorage.setItem(what, String((args as Record<string, unknown>)[field]));
}

function answerOpenPage(args: unknown): null {
  if (wanted("browser") === "none") {
    const reason: NoBrowser = { address: "https://example.org/game" };
    throw reason;
  }
  note("opened", args, "page");
  return null;
}

const saves = new SavesStandIn(wanted("saves"), wanted("files"));

/** The commands of Load game. */
function answerSaves(command: string, args: unknown): unknown {
  const { id, ids, name } = args as { id: string; ids: string[]; name: string };
  switch (command) {
    case "get_saved_games":
      return saves.list();
    case "load_save":
      return saves.load(id);
    case "rename_save":
      return saves.rename(id, name);
    case "delete_saves":
      return saves.delete(ids);
    case "can_move_saves":
      return saves.canMove();
    case "export_save":
      return saves.export(id, name);
    case "import_save":
      return saves.import();
    default:
      throw new Error(`no answer for ${command}`);
  }
}

function answerNews(command: string, args: unknown): unknown {
  switch (command) {
    case "get_articles":
      return answerArticles(wanted("news"), args as { language: string; most: number });
    case "get_article": {
      const article = args as { language: string; number: number };
      return answerArticle(wanted("news"), article, asides.of(article.number));
    }
    case "talk_about_article": {
      const { number, approach } = args as { number: number; approach: Approach };
      return asides.talk(number, approach);
    }
    case "stand_by_player": {
      const { number, stand } = args as { number: number; stand: Stand };
      return asides.stand(number, stand);
    }
    default:
      return answerSaves(command, args);
  }
}

function answerNextMatch() {
  switch (wanted("matches")) {
    case "broken":
      throw new Error("the matches are broken");
    case "none":
      return null;
    default:
      return time.next();
  }
}

function answerMatchesToday() {
  if (wanted("matches") === "broken") {
    throw new Error("the matches are broken");
  }
  return time.today();
}

function answerPages(command: string, args: unknown): unknown {
  return command === "get_player"
    ? answerPlayer(wanted("player"), (args as { id: string }).id, { squad, inbox: inbox.list() })
    : answerNews(command, args);
}

/** Stands in for the Rust side in browser tests. */
export function answerCommands(): void {
  mockWindows("main");
  mockIPC((command, args) => {
    switch (command) {
      case "can_quit":
        return wanted("quit") !== "none";
      case "plugin:window|close":
        return note("closed", args, "label");
      case "open_page":
        return answerOpenPage(args);
      case "get_about":
        return about;
      case "get_career":
        return answerCareer();
      case "get_offer":
        return answerOffer();
      case "open_photo":
        return answerOpenPhoto(args);
      case "cut_photo":
        return answerCutPhoto(args);
      case "start_career":
        return answerStart(args);
      case "get_settings":
        return answerSettings();
      case "save_settings":
        return answerSave();
      case "get_next_match":
        return answerNextMatch();
      case "get_matches_today":
        return answerMatchesToday();
      case "get_inbox":
        return inbox.list();
      case "answer_message": {
        const { number, approach } = args as { number: number; approach: Approach };
        return inbox.answer(number, approach);
      }
      case "go_on":
        return inbox.goOn((args as { left: number[] }).left, () => time.goOn());
      case "play_match":
        return time.play();
      case "get_rival_pictures":
        return { "player:zeca": PICTURE };
      case "get_player_pictures":
      case "get_squad_pictures":
      case "get_article_pictures":
      case "get_offered_pictures":
        return answerPictures();
      case "get_squad":
        return answerSquad();
      case "get_tournaments":
        return answerTournaments(wanted("tournaments"));
      case "get_tournament":
        return answerTournament(
          time.page(),
          wanted("tournaments"),
          args as { id: string; split: string | null },
        );
      default:
        return answerPages(command, args);
    }
  });
}
