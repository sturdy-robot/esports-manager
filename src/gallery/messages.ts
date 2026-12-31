// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { type FluentBundle, FluentResource } from "@fluent/bundle";
import english from "../../locales/en/gallery.ftl?raw";
import portuguese from "../../locales/pt-BR/gallery.ftl?raw";
import { messagesFor } from "../lib/languages";

/** The game's messages, and the gallery's samples. */
export function galleryMessagesFor(tag: string): FluentBundle {
  const bundle = messagesFor(tag);
  bundle.addResource(new FluentResource(tag === "pt-BR" ? portuguese : english));
  return bundle;
}
