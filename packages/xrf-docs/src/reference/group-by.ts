/**
 * Groups items by a name, the groups in the order of their first items.
 */
export function groupBy<T>(items: ReadonlyArray<T>, getName: (item: T) => string): Map<string, Array<T>> {
  const groups: Map<string, Array<T>> = new Map();

  for (const item of items) {
    const name: string = getName(item);

    groups.set(name, [...(groups.get(name) ?? []), item]);
  }

  return groups;
}
