// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

interface CrestProps {
  /** The text of an SVG picture. Without one, the team has an empty square. */
  readonly logo: string | null | undefined;
}

/** A team, always beside its name. */
export function Crest({ logo }: CrestProps) {
  // As an image, a mod's picture can't run scripts or load anything.
  return logo ? (
    <img
      alt=""
      src={`data:image/svg+xml,${encodeURIComponent(logo)}`}
      className="size-10 shrink-0 object-contain"
    />
  ) : (
    <span aria-hidden="true" className="size-10 shrink-0 border border-control bg-meter-track" />
  );
}
