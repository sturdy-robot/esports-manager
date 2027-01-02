// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

interface MeterProps {
  /** From 0 to 100. */
  readonly least: number;
  /** The end of a range, which is lighter than the part before it. */
  readonly most: number;
}

/** A bar, always beside its number. */
export function Meter({ least, most }: MeterProps) {
  return (
    <span aria-hidden="true" className="flex h-1.5 min-w-8 grow bg-meter-track">
      <span className="bg-meter" style={{ width: `${least}%` }} />
      <span className="bg-meter opacity-50" style={{ width: `${most - least}%` }} />
    </span>
  );
}
