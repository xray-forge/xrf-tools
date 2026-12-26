import { findLastSeparator } from "@xrf/path";

/**
 * Rank of a match, best first. The numbers are only compared with each other.
 */
export enum ESearchRank {
  EXACT = 0,
  /** File name equal to the query without its extension, such as "dialogs" for `dialogs.xml`. */
  EXACT_LEAF = 1,
  /** File name that starts with the query. */
  LEAF_PREFIX = 2,
  /** Match at the start of a directory or of a dot-separated word. */
  SEGMENT = 3,
  SUBSTRING = 4,
  /** Match only in secondary text, such as documentation. */
  SECONDARY = 5,
}

export interface ISearchIndexEntry<T> {
  item: T;
  /** Lower-case text the item is ranked by. */
  text: string;
  /** Index where the last path segment starts. */
  leafAt: number;
  /** Index where the extension's dot is, or the text's length without one. */
  stemEnd: number;
  /** Lower-case extra text, such as documentation, always ranked below a match in `text`. */
  secondary: string;
}

export interface IRankedSearchOutcome<T> {
  results: Array<T>;
  /** Number of all matches, not only the returned ones. */
  total: number;
}

/**
 * Characters that end a word inside a path; only a path separator also starts a new leaf.
 */
const SEGMENT_SEPARATORS: string = "\\/.";

/**
 * Prepares items for repeated searching, so lowercasing and path scanning run once per dataset.
 *
 * @param items - Items to index.
 * @param toSearchText - Returns the text an item is ranked by.
 * @param toSecondaryText - Returns extra text to match, ranked below every match in the first.
 * @returns One entry per item, in order.
 */
export function buildSearchIndex<T>(
  items: ReadonlyArray<T>,
  toSearchText: (item: T) => string,
  toSecondaryText?: (item: T) => string
): Array<ISearchIndexEntry<T>> {
  return items.map((item: T) => {
    const text: string = toSearchText(item).toLowerCase();

    const leafAt: number = findLastSeparator(text) + 1;
    const dotAt: number = text.lastIndexOf(".");
    const stemEnd: number = dotAt > leafAt ? dotAt : text.length;

    return { item, text, leafAt, stemEnd, secondary: toSecondaryText?.(item).toLowerCase() ?? "" };
  });
}

function getRank(entry: ISearchIndexEntry<unknown>, query: string, matchAt: number): ESearchRank {
  if (entry.text.length === query.length) {
    return ESearchRank.EXACT;
  }

  // A directory may match earlier in the text, but a match at the file name ranks higher.
  if (entry.text.startsWith(query, entry.leafAt)) {
    return entry.stemEnd - entry.leafAt === query.length ? ESearchRank.EXACT_LEAF : ESearchRank.LEAF_PREFIX;
  }

  // A match right after a separator names a directory or a word, so it ranks above one in the middle of a word.
  for (let at: number = matchAt; at !== -1; at = entry.text.indexOf(query, at + 1)) {
    if (at === 0 || SEGMENT_SEPARATORS.includes(entry.text[at - 1])) {
      return ESearchRank.SEGMENT;
    }
  }

  return ESearchRank.SUBSTRING;
}

/**
 * Finds and ranks the entries that match a query.
 *
 * Equal ranks are ordered by name. Every entry is visited, so the total is exact.
 *
 * @param index - Entries from {@link buildSearchIndex}.
 * @param rawQuery - Query, trimmed and lowercased before matching; an empty one matches nothing.
 * @param limit - Most results to return.
 * @returns The best results and the number of all matches.
 */
export function rankedSearch<T>(
  index: ReadonlyArray<ISearchIndexEntry<T>>,
  rawQuery: string,
  limit: number
): IRankedSearchOutcome<T> {
  const query: string = rawQuery.trim().toLowerCase();

  if (!query) {
    return { results: [], total: 0 };
  }

  const matches: Array<{ entry: ISearchIndexEntry<T>; rank: ESearchRank }> = [];

  for (const entry of index) {
    const matchAt: number = entry.text.indexOf(query);

    if (matchAt !== -1) {
      matches.push({ entry, rank: getRank(entry, query, matchAt) });
    } else if (entry.secondary.includes(query)) {
      // A match in the documentation only sorts below every name match.
      matches.push({ entry, rank: ESearchRank.SECONDARY });
    }
  }

  matches.sort((first, second) => first.rank - second.rank || first.entry.text.localeCompare(second.entry.text));

  return {
    results: matches.slice(0, limit).map((match) => match.entry.item),
    total: matches.length,
  };
}
