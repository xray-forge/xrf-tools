/**
 * Filters entries by a part of their name, ignoring case and spaces around the query.
 *
 * @param items - Entries to filter.
 * @param filter - Text of the filter field.
 * @param getName - Returns the name of one entry.
 * @returns The matching entries in their order, or the same list for an empty query.
 */
export function filterByName<T>(items: Array<T>, filter: string, getName: (item: T) => string): Array<T>;
export function filterByName<T>(
  items: ReadonlyArray<T>,
  filter: string,
  getName: (item: T) => string
): ReadonlyArray<T>;
export function filterByName<T>(
  items: ReadonlyArray<T>,
  filter: string,
  getName: (item: T) => string
): ReadonlyArray<T> {
  const needle: string = filter.trim().toLowerCase();

  return needle ? items.filter((item: T) => getName(item).toLowerCase().includes(needle)) : items;
}
