// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useMutation, useQueryClient } from "@tanstack/react-query";
import { commands, type NotMoved } from "../bindings";
import { refreshDay } from "../lib/careerQueries";

/**
 * Moves time forward to the next thing that needs the user. It takes the
 * numbers of the messages that the user leaves unanswered.
 */
export function useGoOn() {
  const client = useQueryClient();
  return useMutation<null, NotMoved, number[]>({
    mutationFn: (left) => commands.goOn(left),
    // The days before a problem are kept, so the pages change either way.
    onSettled: () => refreshDay(client),
  });
}

/** Plays today's match. It is busy until the pages have the result. */
export function usePlayMatch() {
  const client = useQueryClient();
  return useMutation<null, NotMoved>({
    mutationFn: () => commands.playMatch(),
    onSettled: () => refreshDay(client),
  });
}
