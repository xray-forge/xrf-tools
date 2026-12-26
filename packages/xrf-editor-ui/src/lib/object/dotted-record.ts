import { isRecord } from "@xrf/types";

/**
 * Values by dotted key, where each key is the path through the nested groups, such as `shadows.contact.steps`.
 */
export type TDottedRecord<T = unknown> = Record<string, T>;

/**
 * Flattens nested groups to dotted keys; an array counts as one value.
 *
 * @param value - Nested groups, or a single value.
 * @param prefix - Dotted key of `value` itself, or empty at the root.
 */
export function flattenDottedRecord(value: unknown, prefix: string = ""): TDottedRecord {
  if (!isRecord(value)) {
    return value === undefined ? {} : { [prefix]: value };
  }

  const flat: TDottedRecord = {};

  for (const [key, child] of Object.entries(value)) {
    Object.assign(flat, flattenDottedRecord(child, prefix ? `${prefix}.${key}` : key));
  }

  return flat;
}

/**
 * Rebuilds the nested groups from dotted keys.
 */
export function unflattenDottedRecord(flat: Readonly<TDottedRecord>): Record<string, unknown> {
  const nested: Record<string, unknown> = {};

  for (const [key, value] of Object.entries(flat)) {
    const parts: Array<string> = key.split(".");
    let group: Record<string, unknown> = nested;

    for (const part of parts.slice(0, -1)) {
      group[part] = isRecord(group[part]) ? group[part] : {};
      group = group[part] as Record<string, unknown>;
    }

    group[parts[parts.length - 1]] = value;
  }

  return nested;
}
