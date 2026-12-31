// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { FluentBundle, FluentResource } from "@fluent/bundle";
import { negotiateLanguages } from "@fluent/langneg";
import type { ReactLocalization } from "@fluent/react";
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

/** The user's choice, or the system's when this build doesn't have it. */
export function languageToUse(
  chosen: string | null | undefined,
  requested: readonly string[],
  isRelease: boolean,
): string {
  const language = availableLanguages(isRelease).find(({ tag }) => tag === chosen);
  return language?.tag ?? pickLanguage(requested);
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
  // The game's English is British, so its dates are too.
  const formats = tag === PORTUGUESE.tag ? PORTUGUESE.tag : "en-GB";
  const bundle = new FluentBundle(
    formats,
    tag === PSEUDO.tag ? { transform: pseudolocalize } : undefined,
  );
  bundle.addResource(new FluentResource(tag === PORTUGUESE.tag ? portuguese : english));
  return bundle;
}

/** The language that the messages are in. */
export function languageOf(l10n: ReactLocalization): string {
  const [bundle] = l10n.bundles;
  return bundle?.locales[0] ?? ENGLISH.tag;
}
