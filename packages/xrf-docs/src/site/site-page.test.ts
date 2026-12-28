import { describe, expect, it } from "@jest/globals";

import { createSitePage } from "#/site/site-page";

describe("createSitePage", () => {
  it.each([
    ["index.html", ""],
    ["cli/index.html", "cli/"],
    ["cli/level/build.html", "cli/level/build"],
    ["cli/reindex.html", "cli/reindex"],
  ])("addresses %s without its extension or a directory's index", (file, path) => {
    expect(createSitePage(file, "").path).toBe(path);
  });
});
