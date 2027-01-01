// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { type ReactLocalization, useLocalization } from "@fluent/react";
import { useState } from "react";
import type { NotStarted, Offer } from "../../bindings";
import { MenuFrame, type MenuFrameProps } from "../../components/MenuFrame";
import { Banner } from "../../components/ui/Banner";
import { Button } from "../../components/ui/Button";
import { Steps } from "../../components/ui/Steps";
import { useStartCareer } from "../../hooks/useStartCareer";
import { CoachStep } from "./CoachStep";
import { choicesOf, type Draft, firstDraft, nameProblem } from "./choices";
import { StartStep } from "./StartStep";
import { TeamStep } from "./TeamStep";
import { WorldStep } from "./WorldStep";

const STEPS = ["world", "coach", "team", "start"] as const;
export type Step = (typeof STEPS)[number];

interface WizardProps extends Pick<MenuFrameProps, "theme" | "onThemeSwitch" | "onLeave"> {
  readonly offer: Offer;
  readonly onStarted: () => void;
}

/** The four steps. What the user chose stays when they go back. */
export function Wizard({ offer, onStarted, onLeave, ...look }: WizardProps) {
  const { l10n } = useLocalization();
  const [place, setPlace] = useState(0);
  const [draft, setDraft] = useState(() => firstDraft(offer));
  const [isChecked, setChecked] = useState(false);
  const career = useStartCareer(onStarted);

  const step = STEPS[place] ?? "world";
  const words = wordsOf(l10n);
  const change = (part: Partial<Draft>) => setDraft((now) => ({ ...now, ...part }));
  const props = { offer, draft, onChange: change };

  function next(): void {
    const isCoachReady =
      draft.pronouns !== undefined &&
      draft.country !== undefined &&
      !nameProblem(draft.name, offer.longest_name);
    if (step === "coach" && !isCoachReady) {
      setChecked(true);
    } else {
      setPlace(place + 1);
    }
  }
  function start(): void {
    const choices = choicesOf(draft);
    if (choices) {
      career.mutate(choices);
    }
  }

  return (
    <MenuFrame
      {...look}
      onLeave={onLeave}
      leaveIcon="close"
      name={l10n.getString("menu-new")}
      title={words[step].question}
      steps={
        <Steps
          label={l10n.getString("new-steps")}
          names={STEPS.map((one) => words[one].name)}
          current={place}
          onReturn={setPlace}
        />
      }
      footer={
        <WizardButtons
          isLast={step === "start"}
          isStarting={career.isPending}
          onBack={() => (place === 0 ? onLeave() : setPlace(place - 1))}
          onNext={next}
          onStart={start}
        />
      }
    >
      {career.isError && (
        <Banner
          kind="error"
          title={l10n.getString("new-failed")}
          help={whyNot(l10n, career.error)}
          action={{ label: l10n.getString("state-retry"), icon: "retry", onPress: start }}
        />
      )}
      {step === "world" && <WorldStep offer={offer} />}
      {step === "coach" && <CoachStep {...props} isChecked={isChecked} />}
      {step === "team" && <TeamStep {...props} />}
      {step === "start" && <StartStep {...props} onReturn={(to) => setPlace(STEPS.indexOf(to))} />}
    </MenuFrame>
  );
}

interface WizardButtonsProps {
  readonly isLast: boolean;
  readonly isStarting: boolean;
  readonly onBack: () => void;
  readonly onNext: () => void;
  readonly onStart: () => void;
}

function WizardButtons({ isLast, isStarting, onBack, onNext, onStart }: WizardButtonsProps) {
  const { l10n } = useLocalization();
  return (
    <>
      <Button icon="back" label={l10n.getString("new-back")} onPress={onBack} />
      {isLast ? (
        <Button
          kind="main"
          icon="resume"
          label={l10n.getString("new-start")}
          onPress={onStart}
          state={
            isStarting
              ? { status: "busy", label: l10n.getString("new-starting") }
              : { status: "ready" }
          }
        />
      ) : (
        <Button kind="main" icon="continue" label={l10n.getString("new-next")} onPress={onNext} />
      )}
    </>
  );
}

interface StepWords {
  readonly name: string;
  readonly question: string;
}

function wordsOf(l10n: ReactLocalization): Record<Step, StepWords> {
  return {
    world: { name: l10n.getString("new-world"), question: l10n.getString("new-world-question") },
    coach: { name: l10n.getString("new-coach"), question: l10n.getString("new-coach-question") },
    team: { name: l10n.getString("new-team"), question: l10n.getString("new-team-question") },
    start: { name: l10n.getString("new-when"), question: l10n.getString("new-when-question") },
  };
}

function whyNot(l10n: ReactLocalization, reason: NotStarted): string {
  switch (reason) {
    case "full":
      return l10n.getString("settings-disk-full");
    case "refused":
      return l10n.getString("settings-refused");
    case "no_world":
    case "not_offered":
      return l10n.getString("new-world-changed");
    case "bad_name":
      return l10n.getString("new-coach-name-refused");
  }
}
