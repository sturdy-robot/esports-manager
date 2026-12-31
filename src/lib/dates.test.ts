// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { afterEach, expect, test, vi } from "vitest";
import { gameDay } from "./dates";
import { messagesFor } from "./languages";

function shown(tag: string, day: string): string {
  const bundle = messagesFor(tag);
  const pattern = bundle.getMessage("career-today")?.value;
  return pattern ? bundle.formatPattern(pattern, { day: gameDay(day) }) : "";
}

afterEach(() => {
  vi.unstubAllEnvs();
});

test("a day stays the same west of Greenwich", () => {
  vi.stubEnv("TZ", "America/Sao_Paulo");
  expect(shown("en", "2027-02-10")).toBe("Wednesday 10 February");
  expect(shown("pt-BR", "2027-02-10")).toBe("quarta-feira, 10 de fevereiro");
});
