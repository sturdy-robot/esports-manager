// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

const SIZES = {
  /** In a sentence. */
  text: "size-5",
  tiny: "size-6",
  row: "size-7",
  small: "size-8",
  normal: "size-10",
  /** In a match, beside a larger name. */
  match: "size-12",
  /** Over the scene of an article. It shrinks when large text leaves no room. */
  story: "size-[min(3.5rem,20cqw)]",
  lead: "size-[min(6rem,24cqw)]",
  large: "size-18",
  /** Beside the title of its own page. */
  title: "size-11 md:size-16",
} as const;

interface CrestProps {
  readonly size?: keyof typeof SIZES;
  /** The text of an SVG picture. Without one, the team has an empty square. */
  readonly logo: string | null | undefined;
}

/** A team, always beside its name. */
export function Crest({ logo, size = "normal" }: CrestProps) {
  // As an image, a mod's picture can't run scripts or load anything.
  return logo ? (
    <img
      alt=""
      src={`data:image/svg+xml,${encodeURIComponent(logo)}`}
      className={`shrink-0 object-contain ${SIZES[size]}`}
    />
  ) : (
    <span
      aria-hidden="true"
      className={`shrink-0 border border-control bg-meter-track ${SIZES[size]}`}
    />
  );
}
