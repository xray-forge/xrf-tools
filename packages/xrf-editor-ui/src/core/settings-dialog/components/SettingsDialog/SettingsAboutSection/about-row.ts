import { Nullable } from "@xrf/types";

/**
 * Labelled fact with an optional link.
 */
export interface IAboutRow {
  label: string;
  value: string;
  href?: string;
}

/**
 * Creates rows, dropping those without a value.
 *
 * @param rows - Label, value and optional link of each row.
 * @returns The rows that have a value, in the given order.
 */
export function statedRows(rows: Array<[string, Nullable<string>, string?]>): Array<IAboutRow> {
  return rows.flatMap(([label, value, href]) => (value ? [{ label, value, href }] : []));
}
