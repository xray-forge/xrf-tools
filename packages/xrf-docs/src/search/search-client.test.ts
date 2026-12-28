import { describe, expect, it } from "@jest/globals";

import {
  type IPagefind,
  type ISearchResult,
  putExactFirst,
  SEARCH_RESULT_LIMIT,
  searchSite,
} from "#/search/search-client";

function createResult(title: string): ISearchResult {
  return { url: `/${title}`, title, trail: "CLI", text: "" };
}

describe("putExactFirst", () => {
  it.each([
    ["dest", "-d, --dest <dest>"],
    ["--dest", "-d, --dest <dest>"],
    ["-d", "-d, --dest <dest>"],
    ["--report", "--report <PATH>"],
    ["path", "<path>"],
    ["XRF-CLI level build", "xrf-cli level build"],
    ["audio.volume", "audio.volume"],
  ])("puts the entry named %s first", (query, title) => {
    const results: Array<ISearchResult> = [createResult("first"), createResult("second"), createResult(title)];

    expect(putExactFirst(results, query).map((result) => result.title)).toEqual([title, "first", "second"]);
  });

  it("keeps the order of results that only contain the query", () => {
    const results: Array<ISearchResult> = [createResult("destination"), createResult("--dest-root <path>")];

    expect(putExactFirst(results, "dest")).toEqual(results);
  });
});

describe("searchSite", () => {
  it("searches for the words in brackets, which Pagefind would ignore", async () => {
    const queries: Array<string> = [];

    const pagefind: IPagefind = {
      options: async () => {},
      search: async (query) => {
        queries.push(query);

        return { results: [] };
      },
    };

    await searchSite(pagefind, "build <path>");

    expect(queries).toEqual(["build  path "]);
  });

  it("reads no more results than it returns", async () => {
    let read: number = 0;

    const pagefind: IPagefind = {
      options: async () => {},
      search: async () => ({
        results: Array.from({ length: SEARCH_RESULT_LIMIT + 5 }, (_, index) => ({
          data: async () => {
            read += 1;

            return { url: `/${index}`, meta: { title: `entry ${index}`, trail: "CLI" } };
          },
        })),
      }),
    };

    await expect(searchSite(pagefind, "entry")).resolves.toHaveLength(SEARCH_RESULT_LIMIT);
    expect(read).toBe(SEARCH_RESULT_LIMIT);
  });
});
