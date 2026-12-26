/**
 * Shared empty list, for a stable default that never changes identity.
 *
 * Fits a `ReadonlyArray<T>` of any element type. It is frozen, so adding to it throws.
 */
export const EMPTY_ARRAY: ReadonlyArray<never> = Object.freeze([]);

/**
 * Copies a list without the entry at `index`.
 *
 * @param items - List to copy.
 * @param index - Position to drop; one outside the list drops nothing.
 * @returns A new list.
 */
export function withoutAt<T>(items: Array<T>, index: number): Array<T> {
  return items.filter((_, at) => at !== index);
}

/**
 * Copies a list with the entry at `index` replaced.
 *
 * @param items - List to copy.
 * @param index - Position to replace; one outside the list replaces nothing.
 * @param value - Replacement value.
 * @returns A new list.
 */
export function withValueAt<T>(items: Array<T>, index: number, value: T): Array<T> {
  return items.map((item, at) => (at === index ? value : item));
}
