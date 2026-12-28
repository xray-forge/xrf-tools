import { afterEach, beforeEach, describe, expect, it, jest } from "@jest/globals";
import { nextTick } from "vue";

import type { IPagefind } from "#/search/search-client";
import { type ISearch, useSearch } from "#/search/use-search";

// Answers a query with one result named after it.
const PAGEFIND: IPagefind = {
  options: async () => {},
  search: async (query) => ({
    results: [{ data: async () => ({ url: `/${query}`, meta: { title: query, trail: "CLI", text: "" } }) }],
  }),
};

async function type(search: ISearch, query: string): Promise<void> {
  search.query.value = query;
  await nextTick();
}

function getTitles(search: ISearch): Array<string> {
  return search.results.value.map((result) => result.title);
}

describe("useSearch", () => {
  beforeEach(() => {
    jest.useFakeTimers();
  });

  afterEach(() => {
    jest.useRealTimers();
  });

  it("searches once typing pauses, and is pending until then", async () => {
    const load = jest.fn(async () => PAGEFIND);
    const search: ISearch = useSearch(load);

    await type(search, "le");
    await type(search, "level");

    expect(search.isPending.value).toBe(true);
    expect(load).not.toHaveBeenCalled();

    await jest.runAllTimersAsync();

    expect(search.isPending.value).toBe(false);
    expect(search.status.value).toBe("ready");
    expect(getTitles(search)).toEqual(["level"]);
  });

  it("clears the results with the query", async () => {
    const search: ISearch = useSearch(async () => PAGEFIND);

    await type(search, "level");
    await jest.runAllTimersAsync();
    await type(search, " ");

    expect(search.isPending.value).toBe(false);
    expect(search.status.value).toBe("idle");
    expect(getTitles(search)).toEqual([]);
  });

  it("loads the index again after it failed to load", async () => {
    const load = jest.fn(async () => PAGEFIND).mockRejectedValueOnce(new Error("offline"));
    const search: ISearch = useSearch(load);

    await type(search, "level");
    await jest.runAllTimersAsync();

    expect(search.status.value).toBe("failed");

    await type(search, "levels");
    await jest.runAllTimersAsync();

    expect(search.status.value).toBe("ready");
    expect(getTitles(search)).toEqual(["levels"]);
  });
});
