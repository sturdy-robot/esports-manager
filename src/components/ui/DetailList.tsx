// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

interface DetailListProps {
  readonly details: readonly { readonly name: string; readonly value: string }[];
}

/** Names and values. */
export function DetailList({ details }: DetailListProps) {
  return (
    <dl>
      {details.map(({ name, value }) => (
        <div
          key={name}
          className="flex flex-wrap justify-between gap-x-4 border-divider border-t py-2.5"
        >
          <dt className="text-muted">{name}</dt>
          <dd className="min-w-0 break-words text-end font-semibold">{value}</dd>
        </div>
      ))}
    </dl>
  );
}
