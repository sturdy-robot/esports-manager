// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { FluentBundle, FluentResource } from "@fluent/bundle";
import { negotiateLanguages } from "@fluent/langneg";
import english from "../../locales/en/main.ftl?raw";
import portuguese from "../../locales/pt-BR/main.ftl?raw";
import { pseudolocalize } from "./pseudo";

export interface Language {
  readonly tag: string;
  /** The language's name in that language, so it is never translated. */
  readonly name: string;
}

const ENGLISH: Language = { tag: "en", name: "English" };
const PORTUGUESE: Language = { tag: "pt-BR", name: "Português (Brasil)" };
/** Exposes hard-coded and cut-off text (ADR 0006). Never in a release. */
const PSEUDO: Language = { tag: "en-XA", name: "Pseudo" };

export function availableLanguages(isRelease: boolean): readonly Language[] {
  return isRelease ? [ENGLISH, PORTUGUESE] : [ENGLISH, PORTUGUESE, PSEUDO];
}

/** Picks the shipped language closest to what the system asks for. */
export function pickLanguage(requested: readonly string[]): string {
  const shipped = [ENGLISH.tag, PORTUGUESE.tag];
  const [best] = negotiateLanguages(requested, shipped, {
    defaultLocale: ENGLISH.tag,
    strategy: "lookup",
  });
  return best ?? ENGLISH.tag;
}

export function messagesFor(tag: string): FluentBundle {
  const bundle =
    tag === PSEUDO.tag
      ? new FluentBundle(tag, { transform: pseudolocalize })
      : new FluentBundle(tag);
  bundle.addResource(new FluentResource(tag === PORTUGUESE.tag ? portuguese : english));
  return bundle;
}
