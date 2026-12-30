import { toNameToken } from "#/search/search-name";

interface IPagefindOptions {
  /** Address of the directory that holds the index, when it is not the module's own. */
  basePath?: string;
  /** Prefix of every result's address. */
  baseUrl: string;
  ranking: { metaWeights: Record<string, number> };
}

/**
 * Part of Pagefind's browser module that search uses.
 */
export interface IPagefind {
  options(options: IPagefindOptions): Promise<void>;
  search(query: string): Promise<{ results: Array<{ data(): Promise<IPagefindFragment> }> }>;
}

interface IPagefindFragment {
  url: string;
  meta: Record<string, string>;
}

/**
 * Entry of the site that matches a query.
 */
export interface ISearchResult {
  /** Address with the site's base path. */
  url: string;
  title: string;
  /** Area and headings above the entry, such as `CLI › xrf-cli xray-level build`. */
  trail: string;
  /** Text under the entry's heading. */
  text: string;
}

/**
 * Most results one search returns.
 */
export const SEARCH_RESULT_LIMIT: number = 10;

/**
 * Settings every search of the site runs with.
 */
export const PAGEFIND_OPTIONS: IPagefindOptions = {
  // Records hold the whole address already.
  baseUrl: "/",
  // These are metadata only to be read back. Scored as such, they count again beside their own weights.
  ranking: { metaWeights: { names: 0, trail: 0, text: 0 } },
};

/**
 * Loads the search index of the built site.
 *
 * @param base - Path the site is served under, with a slash at both ends.
 * @throws {Error} If the site has no index, as under the development server.
 */
export async function loadPagefind(base: string): Promise<IPagefind> {
  const pagefind: IPagefind = await import(/* @vite-ignore */ `${base}pagefind/pagefind.js`);

  await pagefind.options(PAGEFIND_OPTIONS);

  return pagefind;
}

/**
 * Returns the best results of a query, those named exactly as it first.
 */
export async function searchSite(pagefind: IPagefind, query: string): Promise<Array<ISearchResult>> {
  const token: string = toNameToken(query);

  const [named, matching] = await Promise.all([
    token ? readFragments(pagefind, token) : [],
    // Pagefind ignores a word in brackets, as an argument's name is written.
    readFragments(pagefind, query.replace(/[<>[\]]/g, " ")),
  ]);

  // Pagefind also finds words close to a token.
  const exact: Array<IPagefindFragment> = named.filter(({ meta }) => meta.names?.split(" ").includes(token));
  const byUrl: Map<string, IPagefindFragment> = new Map(
    [...exact, ...matching].map((fragment) => [fragment.url, fragment])
  );

  return [...byUrl.values()]
    .slice(0, SEARCH_RESULT_LIMIT)
    .map(({ meta, url }) => ({ url, title: meta.title, trail: meta.trail, text: meta.text ?? "" }));
}

async function readFragments(pagefind: IPagefind, query: string): Promise<Array<IPagefindFragment>> {
  const { results } = await pagefind.search(query);

  return Promise.all(results.slice(0, SEARCH_RESULT_LIMIT).map((result) => result.data()));
}
