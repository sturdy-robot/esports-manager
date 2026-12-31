// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

/** Small files would become part of the program, and most flags are never shown. */
const FILES = import.meta.glob<string>("/node_modules/flag-icons/flags/4x3/*.svg", {
  eager: true,
  import: "default",
  query: "?no-inline",
});

interface FlagProps {
  /** Such as `BR` or `GB-ENG`. */
  readonly country: string;
}

/** A country's flag, always beside its name. */
export function Flag({ country }: FlagProps) {
  const file = FILES[`/node_modules/flag-icons/flags/4x3/${country.toLowerCase()}.svg`];
  return (
    <img
      src={file}
      alt=""
      loading="lazy"
      className="h-4.5 w-6 shrink-0 border border-divider object-cover"
    />
  );
}
