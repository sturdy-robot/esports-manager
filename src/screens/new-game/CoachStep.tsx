// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { type ReactLocalization, useLocalization } from "@fluent/react";
import { useMemo } from "react";
import type { Effect, Offer } from "../../bindings";
import { coachPictureName } from "../../components/coachPictureName";
import { countriesByName } from "../../components/countries";
import { Button } from "../../components/ui/Button";
import { ChoiceCards } from "../../components/ui/ChoiceCards";
import { CoachPicture } from "../../components/ui/CoachPicture";
import { Combobox } from "../../components/ui/Combobox";
import { Flag } from "../../components/ui/Flag";
import { Icon } from "../../components/ui/Icon";
import { PicturePicker } from "../../components/ui/PicturePicker";
import { RadioGroup } from "../../components/ui/RadioGroup";
import { TextField } from "../../components/ui/TextField";
import { backgroundWords } from "../../components/worldWords";
import { type Draft, nameProblem } from "./choices";

export interface StepProps {
  readonly offer: Offer;
  readonly draft: Draft;
  readonly onChange: (part: Partial<Draft>) => void;
}

interface CoachStepProps extends StepProps {
  /** Whether the user tried to go on, so what is missing must show. */
  readonly isChecked: boolean;
}

export function CoachStep({ offer, draft, onChange, isChecked }: CoachStepProps) {
  const { l10n } = useLocalization();
  return (
    <div className="grid items-start gap-6 md:grid-cols-2">
      <div className="flex min-w-0 flex-col gap-4 bg-raised p-4">
        <PicturePicker
          label={l10n.getString("new-coach-picture")}
          value={draft.picture}
          onChange={(picture) => onChange({ picture })}
          options={offer.pictures.map((id) => ({
            value: id,
            name: coachPictureName(l10n, id),
            picture: <CoachPicture id={id} size="choice" />,
          }))}
        />
        <Button
          kind="quiet"
          icon="install"
          label={l10n.getString("new-coach-own-picture")}
          state={{ status: "unavailable", reason: l10n.getString("menu-soon") }}
        />
        <TextField
          label={l10n.getString("new-coach-name")}
          error={isChecked ? nameError(l10n, draft.name, offer.longest_name) : undefined}
          value={draft.name}
          onChange={(name) => onChange({ name })}
        />
        <RadioGroup
          label={l10n.getString("new-coach-pronouns")}
          help={l10n.getString("new-coach-pronouns-help")}
          error={
            isChecked && draft.pronouns === undefined
              ? l10n.getString("new-coach-pronouns-empty")
              : undefined
          }
          value={draft.pronouns}
          options={[
            { value: "she", label: l10n.getString("pronouns-she") },
            { value: "he", label: l10n.getString("pronouns-he") },
            { value: "they", label: l10n.getString("pronouns-they") },
          ]}
          onChange={(pronouns) => onChange({ pronouns })}
        />
        <Nationality offer={offer} draft={draft} onChange={onChange} isChecked={isChecked} />
      </div>
      <section aria-labelledby="new-background" className="flex min-w-0 flex-col gap-2">
        <h2 id="new-background" className="font-semibold text-card">
          {l10n.getString("new-coach-background")}
        </h2>
        <ChoiceCards
          label={l10n.getString("new-coach-background")}
          value={draft.background}
          onChange={(background) => onChange({ background })}
          options={offer.backgrounds.map((background) => {
            const { icon, name, about } = backgroundWords(l10n, background);
            return {
              value: background.id,
              picture: <Icon name={icon} size="large" />,
              title: name,
              children: (
                <>
                  <span className="block text-muted">{about}</span>
                  {background.effects.map((effect) => (
                    <EffectLine key={effect} effect={effect} />
                  ))}
                </>
              ),
            };
          })}
        />
      </section>
    </div>
  );
}

/** What the background changes in the game, unlike the story above it. */
function EffectLine({ effect }: { readonly effect: Effect }) {
  const { l10n } = useLocalization();
  return (
    <span className="mt-1 flex items-start gap-2">
      <span className="flex h-lh shrink-0 items-center text-link">
        <Icon name="add" />
      </span>
      <span className="min-w-0 break-words">{effectText(l10n, effect)}</span>
    </span>
  );
}

function effectText(l10n: ReactLocalization, effect: Effect): string {
  switch (effect) {
    case "close_rival_ranges":
      return l10n.getString("effect-close-rival-ranges");
  }
}

function nameError(l10n: ReactLocalization, name: string, longest: number): string | undefined {
  switch (nameProblem(name, longest)) {
    case "empty":
      return l10n.getString("new-coach-name-empty");
    case "long":
      return l10n.getString("new-coach-name-long", { most: longest });
    case undefined:
      return undefined;
  }
}

function Nationality({ offer, draft, onChange, isChecked }: CoachStepProps) {
  const { l10n } = useLocalization();
  const countries = useMemo(
    () =>
      countriesByName(l10n, offer.countries).map(({ code, name, alias }) => ({
        value: code,
        label: name,
        picture: <Flag country={code} />,
        ...(alias !== undefined && { alias }),
      })),
    [l10n, offer.countries],
  );
  const isMissing = isChecked && draft.country === undefined;
  return (
    <Combobox
      label={l10n.getString("new-coach-country")}
      error={isMissing ? l10n.getString("new-coach-country-empty") : undefined}
      example={l10n.getString("new-coach-country-example")}
      value={draft.country}
      options={countries}
      onChange={(country) => onChange({ country })}
      count={(count) => l10n.getString("new-coach-country-count", { count })}
      none={(typed) => l10n.getString("new-coach-country-none", { typed })}
    />
  );
}
