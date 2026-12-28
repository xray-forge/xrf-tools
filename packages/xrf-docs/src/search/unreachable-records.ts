import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { pathToFileURL } from "node:url";

import { type IPagefind, PAGEFIND_OPTIONS, searchSite } from "#/search/search-client";
import type { ISearchRecord } from "#/search/search-record";

/**
 * Searches the built site for every record by name and returns those missing from the results.
 *
 * A record is searched for with its page's title, since many commands share an option's name.
 *
 * @param options - Site to search and the records it must find.
 * @param options.base - Path the site is served under, with a slash at both ends.
 * @param options.records - Records the index was written from.
 * @param options.siteDirectory - Directory of the built site.
 */
export async function findUnreachableRecords({
  base,
  records,
  siteDirectory,
}: {
  base: string;
  records: ReadonlyArray<ISearchRecord>;
  siteDirectory: string;
}): Promise<Array<ISearchRecord>> {
  const pagefind: IPagefind = await loadPagefindFrom(join(siteDirectory, "pagefind"));
  const missing: Array<ISearchRecord> = [];

  for (const record of records) {
    const query: string = [record.parents.at(0), record.title].filter(Boolean).join(" ");
    const results = await searchSite(pagefind, query);

    if (!results.some((result) => result.url === `${base}${record.path}`)) {
      missing.push(record);
    }
  }

  return missing;
}

/**
 * Loads Pagefind's browser module in Node, answering its requests from `directory`.
 *
 * The module reads the index with the global `fetch` for as long as it searches, so this replaces it for the process.
 */
async function loadPagefindFrom(directory: string): Promise<IPagefind> {
  const origin: string = "https://pagefind.invalid/";

  globalThis.fetch = async (input) => {
    const { pathname } = new URL(input instanceof Request ? input.url : input, origin);

    return new Response(await readFile(join(directory, pathname)));
  };

  const pagefind = await import(pathToFileURL(join(directory, "pagefind.js")).href);

  await pagefind.options({ ...PAGEFIND_OPTIONS, basePath: origin });

  return pagefind;
}
