// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { FILLS, ICONS, type IconName } from "./icons";

const SIZES = { small: "size-4", normal: "size-5", large: "size-6" } as const;

interface IconProps {
  readonly name: IconName;
  readonly size?: keyof typeof SIZES;
}

/** Decoration for the text beside it. Screen readers skip it. */
export function Icon({ name, size = "normal" }: IconProps) {
  return (
    <svg
      aria-hidden="true"
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={name === "more" ? 3 : 1.7}
      strokeLinecap="round"
      strokeLinejoin="round"
      className={`shrink-0 ${SIZES[size]}`}
    >
      {FILLS[name] && <path d={FILLS[name]} fill="currentColor" stroke="none" />}
      <path d={ICONS[name]} />
    </svg>
  );
}
