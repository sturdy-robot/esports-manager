// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useId } from "react";
import { Icon } from "./Icon";
import type { IconName } from "./icons";

const KINDS = {
  /** The one action that moves the game on. One per screen. */
  main: "border-action bg-action font-semibold text-on-action hover:border-action-hover hover:bg-action-hover active:border-action-pressed active:bg-action-pressed",
  /** A card's own main action. One per card. */
  card: "border-link bg-action-soft font-semibold text-link hover:bg-active active:bg-sunken",
  normal: "border-control text-primary hover:bg-active active:bg-sunken",
  quiet: "border-transparent text-link hover:bg-active active:bg-sunken",
  /** Leads to a question first, because the action can't be undone. */
  danger: "border-danger text-danger hover:bg-active active:bg-sunken",
} as const;

type State =
  | { readonly status: "ready" }
  /** The label says what is happening, such as "Sending the offer". */
  | { readonly status: "busy"; readonly label: string }
  | { readonly status: "unavailable"; readonly reason: string };

interface ButtonProps {
  readonly label: string;
  readonly icon: IconName;
  readonly onPress: () => void;
  readonly kind?: keyof typeof KINDS;
  readonly state?: State;
}

const READY: State = { status: "ready" };

/**
 * An action, as an icon and a short verb. It keeps the focus while it is busy
 * or unavailable, so a keyboard user doesn't lose their place.
 */
export function Button({ label, icon, onPress, kind = "normal", state = READY }: ButtonProps) {
  const reasonId = useId();
  const isReady = state.status === "ready";
  const isUnavailable = state.status === "unavailable";
  const look = isUnavailable ? "border-control border-dashed text-muted" : KINDS[kind];
  // The arrow of "Continue" points onwards, so it follows the word.
  const order = icon === "continue" ? "flex-row-reverse" : "";
  const button = (
    <button
      type="button"
      aria-disabled={!isReady}
      aria-describedby={isUnavailable ? reasonId : undefined}
      onClick={isReady ? onPress : undefined}
      className={`inline-flex min-h-11 min-w-11 items-center justify-center gap-2 border px-4 py-2 text-center font-medium aria-disabled:cursor-default ${order} ${look}`}
    >
      {state.status === "busy" ? <Spinner /> : <Icon name={icon} />}
      <span className="min-w-0 break-words">{state.status === "busy" ? state.label : label}</span>
    </button>
  );
  if (!isUnavailable) {
    return button;
  }
  return (
    <div className="flex flex-col items-start gap-1">
      {button}
      <p id={reasonId} className="text-muted">
        {state.reason}
      </p>
    </div>
  );
}

function Spinner() {
  return (
    <span className="animate-spin">
      <Icon name="busy" />
    </span>
  );
}
