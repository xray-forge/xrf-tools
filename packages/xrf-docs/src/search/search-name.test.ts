import { describe, expect, it } from "@jest/globals";

import { getNameTokens, toNameToken } from "#/search/search-name";

describe("getNameTokens", () => {
  it.each([
    ["dest", "-d, --dest <dest>"],
    ["--dest", "-d, --dest <dest>"],
    ["-d", "-d, --dest <dest>"],
    ["--report", "--report <PATH>"],
    ["path", "<path>"],
    ["XRF-CLI xray-level build", "xrf-cli xray-level build"],
    ["view.shadows.bias", "view.shadows.bias"],
    ["view shadows bias", "view.shadows.bias"],
  ])("has the token of %s for the entry %s", (query, title) => {
    expect(getNameTokens({ parents: [], title })).toContain(toNameToken(query));
  });

  it("has the token of the name after each heading above it", () => {
    const tokens: Array<string> = getNameTokens({ parents: ["inventory commands", "inventory use"], title: "<owner>" });

    expect(tokens).toEqual(["owner", "inventory commands owner", "inventory use owner"].map(toNameToken));
  });

  it("has no token of a longer name", () => {
    expect(getNameTokens({ parents: [], title: "--dest-root <path>" })).not.toContain(toNameToken("dest"));
  });
});

describe("toNameToken", () => {
  it("has nothing for a name without letters", () => {
    expect(toNameToken(" -- ")).toBe("");
  });
});
