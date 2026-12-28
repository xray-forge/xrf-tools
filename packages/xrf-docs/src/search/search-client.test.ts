import { describe, expect, it } from "@jest/globals";

import { type IPagefind, SEARCH_RESULT_LIMIT, searchSite } from "#/search/search-client";
import { getNameTokens, toNameToken } from "#/search/search-name";

/**
 * Creates an index that answers each query with the entries of the given titles.
 */
function createPagefind(answers: Record<string, Array<string>>): IPagefind {
  return {
    options: async () => {},
    search: async (query) => ({
      results: (answers[query] ?? []).map((title) => ({
        data: async () => ({
          url: `/${title}`,
          meta: { title, trail: "CLI", names: getNameTokens({ parents: [], title }).join(" ") },
        }),
      })),
    }),
  };
}

async function search(answers: Record<string, Array<string>>, query: string): Promise<Array<string>> {
  return (await searchSite(createPagefind(answers), query)).map((result) => result.title);
}

describe("searchSite", () => {
  it("puts an entry named exactly as the query first, and lists it once", async () => {
    const answers = { settings: ["audio settings", "Settings"], [toNameToken("settings")]: ["Settings"] };

    await expect(search(answers, "settings")).resolves.toEqual(["Settings", "audio settings"]);
  });

  it("does not raise an entry whose name is only close to the query", async () => {
    const answers = { dest: ["destination", "--dest-root"], [toNameToken("dest")]: ["--dest-root"] };

    await expect(search(answers, "dest")).resolves.toEqual(["destination", "--dest-root"]);
  });

  it("searches for the words in brackets, which Pagefind would ignore", async () => {
    await expect(search({ "build  path ": ["<path>"] }, "build <path>")).resolves.toEqual(["<path>"]);
  });

  it("limits the results", async () => {
    const titles: Array<string> = Array.from({ length: SEARCH_RESULT_LIMIT + 5 }, (_, index) => `entry ${index}`);

    await expect(search({ entry: titles }, "entry")).resolves.toEqual(titles.slice(0, SEARCH_RESULT_LIMIT));
  });
});
