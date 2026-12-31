// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import { type ReactNode, useId } from "react";
import type { Part, Photo } from "../../bindings";
import { IconButton } from "../../components/ui/IconButton";
import type { IconName } from "../../components/ui/icons";
import { Slider } from "../../components/ui/Slider";
import { largestSide, moveBy, resize, stepOf } from "../../lib/part";

interface PartControlsProps {
  readonly photo: Photo;
  readonly part: Part;
  readonly onChange: (part: Part) => void;
}

/** The size and the place of the square, for everyone who doesn't drag it. */
export function PartControls({ photo, part, onChange }: PartControlsProps) {
  const { l10n } = useLocalization();
  const id = useId();
  const step = stepOf(photo);
  const most = largestSide(photo);
  const smaller = l10n.getString("photo-smaller");
  const larger = l10n.getString("photo-larger");
  const size = (icon: IconName, name: string, end: string, change: number, limit: number) => (
    <Step
      icon={icon}
      name={name}
      end={end}
      isAtEnd={part.side === limit}
      onPress={() => onChange(resize(photo, part, part.side + change))}
    />
  );
  const move = (icon: IconName, name: string, right: number, down: number) => {
    const next = moveBy(photo, part, right * step, down * step);
    return (
      <Step
        icon={icon}
        name={name}
        end={l10n.getString("photo-edge", { name })}
        isAtEnd={next.left === part.left && next.top === part.top}
        onPress={() => onChange(next)}
      />
    );
  };
  return (
    <div className="flex flex-col gap-2">
      <Row id={`${id}-size`} name={l10n.getString("photo-size")}>
        {size(
          "remove-one",
          smaller,
          l10n.getString("photo-smallest", { name: smaller }),
          -2 * step,
          photo.least,
        )}
        <Slider
          labelledBy={`${id}-size`}
          value={part.side}
          least={photo.least}
          most={most}
          valueText={l10n.getString("photo-pixels", { side: part.side })}
          onChange={(side) => onChange(resize(photo, part, side))}
        />
        {size("add", larger, l10n.getString("photo-largest", { name: larger }), 2 * step, most)}
      </Row>
      <Row id={`${id}-move`} name={l10n.getString("photo-move")}>
        {move("left", l10n.getString("photo-left"), -1, 0)}
        {move("right", l10n.getString("photo-right"), 1, 0)}
        {move("up", l10n.getString("photo-up"), 0, -1)}
        {move("down", l10n.getString("photo-down"), 0, 1)}
      </Row>
    </div>
  );
}

interface RowProps {
  readonly id: string;
  readonly name: string;
  readonly children: ReactNode;
}

function Row({ id, name, children }: RowProps) {
  return (
    <fieldset aria-labelledby={id} className="flex min-w-0 flex-wrap items-center gap-2">
      <p id={id} className="min-w-18 font-semibold">
        {name}
      </p>
      <div className="flex min-w-0 grow flex-wrap items-center gap-2">{children}</div>
    </fieldset>
  );
}

interface StepProps {
  readonly icon: IconName;
  readonly name: string;
  /** Its name when it can't go further, which also says why. */
  readonly end: string;
  readonly isAtEnd: boolean;
  readonly onPress: () => void;
}

function Step({ icon, name, end, isAtEnd, onPress }: StepProps) {
  return isAtEnd ? (
    <IconButton isUnavailable icon={icon} label={end} />
  ) : (
    <IconButton isFramed icon={icon} label={name} onPress={onPress} />
  );
}
