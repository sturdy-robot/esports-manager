// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import type { ArticleAside, ArticleCard, ArticleList, ArticlePage, TeamSummary } from "../bindings";
import { TAUNT } from "./asides";

const scene = (shape: string) =>
  `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 800 400"><rect width="800" height="400" fill="#16191d"/>${shape}</svg>`;

const LOGO =
  '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10"><path fill="#ffda09" d="M1 1h8v8H1z"/></svg>';

const ARENA = scene(
  '<path fill="#e5203a" d="M0 0h200v400H0z"/><path fill="#27e01a" d="M600 0h200v400H600z"/>',
);
const BUSH = scene('<path fill="#b4cf4a" d="M0 300h800v100H0z"/>');

const team = (name: string): TeamSummary => ({
  id: `team:${name.toLowerCase()}`,
  name,
  logo: LOGO,
});

const CUP = { id: "tournament:cup", name: "Cup", full_name: null, logo: LOGO };

const PAVIO = { id: "player:pavio", nickname: "Pavio" };
const BRASA = { id: "player:brasa", nickname: "Brasa" };

/** An even one is satire, which has no match. A higher number is newer. */
function card(number: number, language: string): ArticleCard {
  const own = matchOrSatire(number, language);
  if (number !== TAUNT) {
    return own;
  }
  const isPortuguese = language === "pt-BR";
  return {
    ...own,
    portal: { name: "Bode Esports", logo: LOGO },
    headline: isPortuguese
      ? "Brasa manda recado para Pavio: “Eu não perco essa disputa”"
      : "Brasa calls out Pavio before they play: “I know I'm better”",
    summary: isPortuguese ? "Os dois jogam no sábado." : "The two play on Saturday.",
    is_mirrored: false,
    result: null,
    rivals: {
      first: { player: PAVIO, team: team("Boitatá") },
      second: { player: BRASA, team: team("Capivaras") },
    },
  };
}

function matchOrSatire(number: number, language: string): ArticleCard {
  const isSatire = number % 2 === 0;
  const isPortuguese = language === "pt-BR";
  const headlines = isPortuguese
    ? [`Capivaras vencem pela ${number}ª vez`, `Moita número ${number} é segura, diz estudo`]
    : [`Capivaras win match ${number}`, `Bush number ${number} is safe, says study`];
  return {
    number,
    // The stand-in career is on 10 February, and each day has one article.
    day: new Date(Date.UTC(2027, 1, 10 - (NEWEST - number))).toISOString().slice(0, 10),
    portal: isSatire
      ? { name: "Diário da Moita", logo: null }
      : { name: "Menos Esports", logo: LOGO },
    headline: headlines[isSatire ? 1 : 0] ?? "",
    summary: isPortuguese ? "Ninguém se surpreendeu." : "Nobody was surprised.",
    drawing: isSatire ? BUSH : ARENA,
    // The match lists the winner second.
    is_mirrored: !isSatire,
    result: isSatire
      ? null
      : {
          first: { team: team("Boitatá"), won: 1 },
          second: { team: team("Capivaras"), won: 2 },
        },
  };
}

/** The number of the newest article. */
const NEWEST = 20;

const newest = (language: string) =>
  Array.from({ length: NEWEST }, (_, index) => card(NEWEST - index, language));

/** With `/?news=none` nobody has written yet, and with `/?news=broken` the save is damaged. */
export function answerArticles(
  wanted: string | null,
  { language, most }: { readonly language: string; readonly most: number },
): ArticleList {
  if (wanted === "broken") {
    throw new Error("the news is broken");
  }
  const articles = wanted === "none" ? [] : newest(language);
  return { articles: articles.slice(0, most), has_more: articles.length > most };
}

export function answerArticle(
  wanted: string | null,
  { language, number }: { readonly language: string; readonly number: number },
  aside: ArticleAside | null,
): ArticlePage | null {
  if (wanted === "broken") {
    throw new Error("the news is broken");
  }
  if (number > NEWEST) {
    return null;
  }
  const { portal } = card(number, language);
  const isSame = (other: ArticleCard) => other.portal.name === portal.name;
  const more = newest(language).filter((other) => isSame(other) && other.number !== number);
  return {
    card: card(number, language),
    aside,
    body: [
      {
        words: [
          { team: team("Capivaras") },
          { text: " beat " },
          { team: team("Boitatá") },
          { text: " 2–1 in " },
          { tournament: CUP },
          { text: "." },
        ],
        quote: null,
      },
      { words: [{ player: PAVIO }, { text: " finished 9/2/5." }], quote: null },
      {
        words: [{ text: "After the match, " }, { player: BRASA }, { text: " spoke:" }],
        quote: [
          { player: PAVIO },
          { text: " won it for " },
          { team: team("Capivaras") },
          { text: ". The " },
          { tournament: CUP },
          { text: " is ours." },
        ],
      },
    ],
    more: more.slice(0, 3),
  };
}
