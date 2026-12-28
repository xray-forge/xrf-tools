import { type Ref, ref, watch } from "vue";

import { type IPagefind, type ISearchResult, searchSite } from "#/search/search-client";

/**
 * Pause in typing after which a search runs, in milliseconds.
 */
const SEARCH_DELAY: number = 80;

export type TSearchStatus = "idle" | "ready" | "failed";

export interface ISearch {
  query: Ref<string>;
  /** Results of the last finished search. */
  results: Ref<Array<ISearchResult>>;
  /** How the last search ended: `idle` with an empty query, `failed` when the index does not load. */
  status: Ref<TSearchStatus>;
  /** Whether the query changed since that search. */
  isPending: Ref<boolean>;
}

/**
 * Searches the site as `query` changes, loading the index at the first search.
 *
 * @param load - Loads the index.
 */
export function useSearch(load: () => Promise<IPagefind>): ISearch {
  const query: Ref<string> = ref("");
  const results: Ref<Array<ISearchResult>> = ref([]);
  const status: Ref<TSearchStatus> = ref("idle");
  const isPending: Ref<boolean> = ref(false);

  let pagefind: Promise<IPagefind> | null = null;

  function finish(ending: TSearchStatus, found: Array<ISearchResult>): void {
    results.value = found;
    status.value = ending;
    isPending.value = false;
  }

  watch(query, (value, _, onCleanup) => {
    let isStale: boolean = false;

    async function run(): Promise<void> {
      try {
        pagefind ??= load();

        const found: Array<ISearchResult> = await searchSite(await pagefind, value);

        if (!isStale) {
          finish("ready", found);
        }
      } catch {
        // The next search tries to load the index again.
        pagefind = null;

        if (!isStale) {
          finish("failed", []);
        }
      }
    }

    if (!value.trim()) {
      finish("idle", []);

      return;
    }

    isPending.value = true;

    const timer = setTimeout(run, SEARCH_DELAY);

    onCleanup(() => {
      isStale = true;
      clearTimeout(timer);
    });
  });

  return { isPending, query, results, status };
}
