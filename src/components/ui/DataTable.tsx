// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import type { ReactNode } from "react";
import { MARKED } from "./marked";

/** The least important columns leave first when the table gets narrow. */
const SHOWN = {
  always: "",
  "when-wide": "hidden @3xl:table-cell",
} as const;

export interface Column<Row> {
  readonly name: string;
  readonly cell: (row: Row) => ReactNode;
  /** Numbers line up at the end. */
  readonly isNumber?: boolean;
  readonly shown?: keyof typeof SHOWN;
}

interface DataTableProps<Row> {
  readonly label: string;
  readonly rows: readonly Row[];
  readonly keyOf: (row: Row) => string;
  /** The first one names the row. */
  readonly columns: readonly [Column<Row>, ...Column<Row>[]];
  /** Rows that are the user's own, such as their league. */
  readonly isMarked?: (row: Row) => boolean;
  /** Few and short columns fit beside something else, so they stay for longer. */
  readonly isSmall?: boolean;
  /** The row where there is no room for columns, as on a phone. */
  readonly compact: (row: Row) => ReactNode;
}

const looks = <Row,>({ isNumber = false, shown = "always" }: Column<Row>) =>
  `border-divider px-2.5 ${isNumber ? "text-end" : "text-start"} ${SHOWN[shown]}`;

/**
 * Rows to compare. It measures its own space, and never scrolls sideways. Its
 * columns share the width, so two tables with the same columns line up.
 */
export function DataTable<Row>({
  label,
  rows,
  keyOf,
  columns,
  compact,
  isSmall = false,
  isMarked = () => false,
}: DataTableProps<Row>) {
  const [first, ...others] = columns;
  return (
    <div className="@container">
      <table
        aria-label={label}
        className={`hidden w-full table-fixed border-collapse ${isSmall ? "@sm:table" : "@xl:table"}`}
      >
        <thead className="text-label text-muted">
          <tr className="border-divider border-b">
            {columns.map((column) => (
              <th key={column.name} scope="col" className={`h-8 font-normal ${looks(column)}`}>
                {column.name}
              </th>
            ))}
          </tr>
        </thead>
        <tbody>
          {rows.map((row) => (
            <tr
              key={keyOf(row)}
              className={`border-divider border-b last:border-b-0 ${isMarked(row) ? MARKED : ""}`}
            >
              <th scope="row" className={`h-11 font-semibold ${looks(first)}`}>
                {first.cell(row)}
              </th>
              {others.map((column) => (
                <td key={column.name} className={looks(column)}>
                  {column.cell(row)}
                </td>
              ))}
            </tr>
          ))}
        </tbody>
      </table>
      <ul aria-label={label} className={isSmall ? "@sm:hidden" : "@xl:hidden"}>
        {rows.map((row) => (
          <li
            key={keyOf(row)}
            className={`border-divider border-b py-3 last:border-b-0 ${isMarked(row) ? MARKED : ""}`}
          >
            {compact(row)}
          </li>
        ))}
      </ul>
    </div>
  );
}
