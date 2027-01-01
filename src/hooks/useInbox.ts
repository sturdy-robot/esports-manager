// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { type Approach, commands, type NotMoved } from "../bindings";
import { INBOX_MESSAGES, refreshDay } from "../lib/careerQueries";

/** The user's messages, or `null` outside a career. */
export function useInbox() {
  return useQuery({ queryKey: [INBOX_MESSAGES], queryFn: () => commands.getInbox() });
}

interface Answer {
  readonly number: number;
  readonly approach: Approach;
}

/** Answers a message. It is busy until the pages show what came of it. */
export function useAnswer() {
  const client = useQueryClient();
  return useMutation<null, NotMoved, Answer>({
    mutationFn: ({ number, approach }) => commands.answerMessage(number, approach),
    onSuccess: () => refreshDay(client),
  });
}
