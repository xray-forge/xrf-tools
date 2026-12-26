import { buildSearchIndex, IRankedSearchOutcome, ISearchIndexEntry, rankedSearch } from "@xrf/search";
import { KeyboardEvent, useCallback, useDeferredValue, useMemo, useState } from "react";

/**
 * Default number of results returned, since rendering each one is expensive.
 */
export const DEFAULT_SEARCH_LIMIT: number = 200;

/**
 * Largest number of items filtered on the keystroke itself; a larger list filters a deferred query.
 */
export const EAGER_SEARCH_LIMIT: number = 2000;

export interface IUseRankedSearchOptions<T> {
  items: ReadonlyArray<T>;
  /** Returns the text an item is ranked by; runs for every item when the list changes. */
  toSearchText: (item: T) => string;
  /** Returns extra text to match, always ranked below a name match. */
  toSecondaryText?: (item: T) => string;
  limit?: number;
  /** Called when the Enter key accepts the active result. */
  onSelect?: (item: T) => void;
}

export interface IUseRankedSearch<T> {
  query: string;
  setQuery: (query: string) => void;
  clear: () => void;
  results: Array<T>;
  /** Number of matches found, which can exceed the results returned. */
  total: number;
  isSearching: boolean;
  /** Whether the results belong to an older query than the one in the field. */
  isStale: boolean;
  activeIndex: number;
  setActiveIndex: (index: number) => void;
  onInputKeyDown: (event: KeyboardEvent<HTMLElement>) => void;
}

/**
 * Searches a large list without blocking the input field.
 *
 * A list past {@link EAGER_SEARCH_LIMIT} filters a deferred query, so React can drop a filter that a newer keystroke
 * made obsolete. Only `limit` results are returned, because rendering rows costs far more than filtering them. Keep
 * `toSearchText` and `toSecondaryText` stable, since a new function rebuilds the index.
 */
export function useRankedSearch<T>({
  items,
  toSearchText,
  toSecondaryText,
  limit = DEFAULT_SEARCH_LIMIT,
  onSelect,
}: IUseRankedSearchOptions<T>): IUseRankedSearch<T> {
  const [query, setQueryValue] = useState<string>("");
  const [activeIndex, setActiveIndex] = useState<number>(0);

  // The field updates at once, and the filter follows at a lower priority.
  const deferredQuery: string = useDeferredValue(query);

  const index: Array<ISearchIndexEntry<T>> = useMemo(
    () => buildSearchIndex(items, toSearchText, toSecondaryText),
    [items, toSearchText, toSecondaryText]
  );

  // A small list never renders a frame of an older query.
  const searchedQuery: string = index.length > EAGER_SEARCH_LIMIT ? deferredQuery : query;

  const outcome: IRankedSearchOutcome<T> = useMemo(
    () => rankedSearch(index, searchedQuery, limit),
    [index, searchedQuery, limit]
  );

  const currentIndex: number = Math.min(activeIndex, Math.max(0, outcome.results.length - 1));

  const setQuery = useCallback((next: string) => {
    setQueryValue(next);
    setActiveIndex(0);
  }, []);

  const clear = useCallback(() => {
    setQueryValue("");
    setActiveIndex(0);
  }, []);

  const onInputKeyDown = useCallback(
    (event: KeyboardEvent<HTMLElement>) => {
      const { results } = outcome;

      if (event.nativeEvent.isComposing || !results.length) {
        return;
      }

      if (event.key === "ArrowDown") {
        event.preventDefault();
        setActiveIndex((current: number) => (Math.min(current, results.length - 1) + 1) % results.length);
      } else if (event.key === "ArrowUp") {
        event.preventDefault();
        setActiveIndex(
          (current: number) => (Math.min(current, results.length - 1) - 1 + results.length) % results.length
        );
      } else if (event.key === "Enter") {
        event.preventDefault();
        onSelect?.(results[currentIndex]);
      }
    },
    [currentIndex, onSelect, outcome]
  );

  return {
    query,
    setQuery,
    clear,
    results: outcome.results,
    total: outcome.total,
    isSearching: Boolean(query.trim()),
    isStale: query !== searchedQuery,
    activeIndex: currentIndex,
    setActiveIndex,
    onInputKeyDown,
  };
}
