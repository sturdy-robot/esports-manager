// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import { useState } from "react";
import { Combobox } from "../components/ui/Combobox";

export function Lists() {
  return (
    <div className="grid basis-full gap-6 md:grid-cols-2">
      <Champions />
      <Opponents />
    </div>
  );
}

function Champions() {
  const { l10n } = useLocalization();
  const [champion, setChampion] = useState<string>();
  return (
    <Combobox
      label={l10n.getString("gallery-champion")}
      example={l10n.getString("gallery-champion-example")}
      value={champion}
      onChange={setChampion}
      count={(count) => l10n.getString("gallery-champion-count", { count })}
      none={(typed) => l10n.getString("gallery-champion-none", { typed })}
      options={[
        { value: "corvo", label: "Corvo", fact: l10n.getString("gallery-assassin") },
        { value: "cobre", label: "Cobre", fact: l10n.getString("gallery-tank") },
        { value: "turco", label: "Turco", fact: l10n.getString("gallery-fighter") },
        { value: "mira", label: "Mira", fact: l10n.getString("gallery-mage") },
        { value: "pipa", label: "Pipa", fact: l10n.getString("gallery-mage") },
        { value: "bagre", label: "Bagre", fact: l10n.getString("gallery-tank") },
      ]}
    />
  );
}

function Opponents() {
  const { l10n } = useLocalization();
  const [opponent, setOpponent] = useState<string>();
  const likely = l10n.getString("gallery-opponent-likely");
  const unlikely = l10n.getString("gallery-opponent-unlikely");
  const place = (number: number) => l10n.getString("gallery-place", { place: number });
  return (
    <Combobox
      label={l10n.getString("gallery-opponent")}
      example={l10n.getString("gallery-opponent-example")}
      value={opponent}
      onChange={setOpponent}
      count={(count) => l10n.getString("gallery-opponent-count", { count })}
      none={(typed) => l10n.getString("gallery-opponent-none", { typed })}
      options={[
        { value: "chaleira", label: "Chaleira", group: likely, fact: place(5) },
        { value: "pindaiba", label: "Pindaíba", group: likely, fact: place(6) },
        {
          value: "trovao",
          label: "Trovão",
          group: unlikely,
          unavailable: l10n.getString("gallery-opponent-refused"),
        },
      ]}
    />
  );
}
