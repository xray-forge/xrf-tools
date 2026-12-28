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
  /** Area and headings above the entry, such as `CLI › xrf-cli level build`. */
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
  // The trail and the text are metadata only to be shown. Scored as such, they count again beside their own weights.
  ranking: { metaWeights: { trail: 0, text: 0 } },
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
  // Pagefind ignores a word in brackets, as an argument's name is written.
  const { results } = await pagefind.search(query.replace(/[<>[\]]/g, " "));

  const fragments: Array<IPagefindFragment> = await Promise.all(
    results.slice(0, SEARCH_RESULT_LIMIT).map((result) => result.data())
  );

  return putExactFirst(
    fragments.map(({ meta, url }) => ({ url, title: meta.title, trail: meta.trail, text: meta.text ?? "" })),
    query
  );
}

/**
 * Moves the results named exactly as the query to the front, keeping the order otherwise.
 */
export function putExactFirst(results: ReadonlyArray<ISearchResult>, query: string): Array<ISearchResult> {
  const name: string = toName(query);

  function getOrder(result: ISearchResult): number {
    return getNames(result.title).includes(name) ? 0 : 1;
  }

  return [...results].sort((first, second) => getOrder(first) - getOrder(second));
}

/**
 * Returns the names an entry's title states: `-d, --dest <dest>` is `d` and `dest`.
 */
function getNames(title: string): Array<string> {
  // An option's name ends where the placeholder of its value starts.
  return [title, ...title.split(",").map((name) => name.replace(/(\S)[\s=]*[<[].*$/, "$1"))].map(toName);
}

/**
 * Drops the case, the dashes of an option and the brackets of an argument.
 */
function toName(text: string): string {
  return text
    .trim()
    .replace(/^[-<[]+|[>\]]+$/g, "")
    .toLowerCase();
}
