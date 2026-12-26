import { AnyObject } from "@xrf/types";

/**
 * Formats a field of a spawn row on one line.
 *
 * Nested lists and objects are bracketed to keep them apart from the outer value: `links: [[1, 1], [2, 1]]`.
 *
 * @param value - Value of the field.
 * @returns Text of the value; `-` when it is missing, `empty` for an empty list.
 */
export function formatSpawnRowDetailsValue(value: unknown): string {
  return formatValue(value, false);
}

function formatValue(value: unknown, isNested: boolean): string {
  if (value === null || value === undefined) {
    return "-";
  }

  if (Array.isArray(value)) {
    if (!value.length) {
      return "empty";
    }

    const items: string = value.map((item: unknown) => formatValue(item, true)).join(", ");

    return isNested ? `[${items}]` : items;
  }

  if (typeof value === "object") {
    const fields: string = Object.entries(value as AnyObject)
      .map(([key, nested]: [string, unknown]) => `${key}: ${formatValue(nested, true)}`)
      .join(", ");

    return isNested ? `{ ${fields} }` : fields;
  }

  return String(value);
}
