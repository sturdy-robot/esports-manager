// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import { type ChangeEvent, type FocusEvent, type KeyboardEvent, useState } from "react";
import { flushSync } from "react-dom";
import { readWholeNumber } from "../../lib/numbers";
import { Field } from "./Field";
import { Icon } from "./Icon";
import { NameTip } from "./NameTip";

interface NumberFieldProps {
  readonly label: string;
  /** Says what the limit is, so nobody has to find it by trying. */
  readonly help: string;
  /** Nothing while the text isn't a number within the limits. The form can't be saved then. */
  readonly value: number | undefined;
  readonly onChange: (value: number | undefined) => void;
  readonly least: number;
  readonly most: number;
  /** How far a button or an arrow key goes. */
  readonly step?: number;
  /** Adds the unit, such as "$16,000" or "2 seasons". */
  readonly format: (value: number) => string;
}

/** A whole number, typed or changed with a button on each side. */
export function NumberField(props: NumberFieldProps) {
  const { label, help, value, least, most, step = 1, format } = props;
  const { l10n } = useLocalization();
  const { text, isTyping, isWrong, move, handlers } = useTypedNumber(props);
  return (
    <Field
      label={label}
      help={help}
      error={isWrong ? l10n.getString("number-wrong", { least, most }) : undefined}
    >
      {(words) => (
        <div className="@container">
          {/* With large text on a small screen, the number takes a row of its own. */}
          <div className="flex @max-[13rem]:flex-wrap border border-control bg-base-surface has-aria-invalid:border-danger has-aria-invalid:inset-ring has-aria-invalid:inset-ring-danger">
            <StepButton
              name={l10n.getString("number-less", { label })}
              icon="remove-one"
              isAtLimit={value === least}
              onPress={() => move(-step)}
            />
            <input
              {...words}
              {...handlers}
              type="text"
              role="spinbutton"
              inputMode="numeric"
              autoComplete="off"
              aria-valuemin={least}
              aria-valuemax={most}
              aria-valuenow={value}
              aria-valuetext={value === undefined ? undefined : format(value)}
              value={isTyping || value === undefined ? text : format(value)}
              className="@max-[13rem]:-order-1 min-h-11 w-full min-w-0 border-divider @max-[13rem]:border-x-0 border-x @max-[13rem]:border-b @max-[13rem]:px-0 px-2 text-center hover:bg-active"
            />
            <StepButton
              name={l10n.getString("number-more", { label })}
              icon="add"
              isAtLimit={value === most}
              onPress={() => move(step)}
            />
          </div>
        </div>
      )}
    </Field>
  );
}

/** Keeps the text as it was typed, because "12," isn't a number yet. */
function useTypedNumber({ value, onChange, least, most, step = 1 }: NumberFieldProps) {
  const { l10n } = useLocalization();
  const [text, setText] = useState("");
  const [phase, setPhase] = useState<"untouched" | "typing" | "left">("untouched");

  const type = (typed: string) => {
    const language = l10n.getBundle("number-wrong")?.locales[0] ?? "en";
    const number = readWholeNumber(typed, language);
    const isAllowed = number !== undefined && number >= least && number <= most;
    setText(typed);
    onChange(isAllowed ? number : undefined);
  };
  const move = (distance: number) => {
    const next = Math.min(most, Math.max(least, (value ?? least) + distance));
    setText(String(next));
    onChange(next);
  };
  const pressKey = (event: KeyboardEvent) => {
    if (event.key === "ArrowUp" || event.key === "ArrowDown") {
      event.preventDefault();
      move(event.key === "ArrowUp" ? step : -step);
    }
  };
  const start = (event: FocusEvent<HTMLInputElement>) => {
    // The unit has to be gone before the first key, or that key lands beside it.
    flushSync(() => {
      setText(value === undefined ? text : String(value));
      setPhase("typing");
    });
    event.target.select();
  };

  return {
    text,
    isTyping: phase === "typing",
    isWrong: phase === "left" && value === undefined,
    move,
    handlers: {
      onFocus: start,
      onBlur: () => setPhase("left"),
      onChange: (event: ChangeEvent<HTMLInputElement>) => type(event.target.value),
      onKeyDown: pressKey,
    },
  };
}

interface StepButtonProps {
  readonly name: string;
  readonly icon: "add" | "remove-one";
  readonly isAtLimit: boolean;
  readonly onPress: () => void;
}

/** It keeps the focus at the limit, so a keyboard user doesn't lose their place. */
function StepButton({ name, icon, isAtLimit, onPress }: StepButtonProps) {
  return (
    <NameTip name={name} onPress={onPress}>
      <button
        type="button"
        aria-label={name}
        aria-disabled={isAtLimit}
        className="grid h-11 w-11 shrink-0 @max-[13rem]:grow select-none place-items-center text-primary hover:bg-active active:bg-sunken aria-disabled:cursor-default aria-disabled:text-muted"
      >
        <Icon name={icon} />
      </button>
    </NameTip>
  );
}
