// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { type ReactLocalization, useLocalization } from "@fluent/react";
import type { Approach } from "../../bindings";
import { Button } from "../ui/Button";

const APPROACHES = [
  "listen",
  "encourage",
  "be-direct",
  "demand-more",
] as const satisfies readonly Approach[];

function nameOf(l10n: ReactLocalization, approach: Approach): string {
  switch (approach) {
    case "listen":
      return l10n.getString("answer-listen");
    case "encourage":
      return l10n.getString("answer-encourage");
    case "be-direct":
      return l10n.getString("answer-be-direct");
    case "demand-more":
      return l10n.getString("answer-demand-more");
  }
}

interface ApproachesProps {
  readonly onChoose: (approach: Approach) => void;
  /** The one that is being saved. */
  readonly saving?: Approach | undefined;
}

/** The ways to talk to a player. None is the right one for everybody. */
export function Approaches({ onChoose, saving }: ApproachesProps) {
  const { l10n } = useLocalization();
  const busy = { status: "busy", label: l10n.getString("answer-saving") } as const;
  return (
    <div className="grid gap-2 @min-[18rem]:grid-cols-2 @min-[44rem]:grid-cols-4">
      {APPROACHES.map((approach) => (
        <Button
          key={approach}
          icon={approach}
          label={nameOf(l10n, approach)}
          // One answer at a time.
          onPress={() => !saving && onChoose(approach)}
          state={approach === saving ? busy : { status: "ready" }}
        />
      ))}
    </div>
  );
}
