import { resolve } from "node:path";

import { describe, expect, it } from "@jest/globals";

import { createWrittenPagePlugin, insertReference, isWrittenPage, REFERENCE_MARK } from "#/reference/written-page";

const ROOT: string = resolve(__dirname, "../..");

describe("insertReference", () => {
  it("puts the generated part where the page asks for it", () => {
    expect(insertReference("cli/index", `Before\n\n${REFERENCE_MARK}\n\nAfter`, "$& | table")).toBe(
      "Before\n\n$& | table\n\nAfter"
    );
    expect(insertReference("start/index", "Text", undefined)).toBe("Text");
  });

  it("refuses a page that hides the generated one, repeats it or asks for one that does not exist", () => {
    expect(() => insertReference("cli/index", "Text", "table")).toThrow("pages/cli/index.md stands for a page");
    expect(() => insertReference("cli/index", REFERENCE_MARK.repeat(2), "table")).toThrow("once");
    expect(() => insertReference("start/index", REFERENCE_MARK, undefined)).toThrow("no page of its address");
  });
});

describe("isWrittenPage", () => {
  it("finds a page written by hand by its address", () => {
    expect(isWrittenPage(ROOT, "cli/index")).toBe(true);
    expect(isWrittenPage(ROOT, "cli/level/build")).toBe(false);
  });
});

describe("createWrittenPagePlugin", () => {
  it("completes only the pages written by hand", () => {
    const { transform } = createWrittenPagePlugin(ROOT, [{ path: "cli/index", content: "table" }]);

    expect(transform(REFERENCE_MARK, resolve(ROOT, "pages/cli/index.md"))).toBe("table");
    expect(transform(REFERENCE_MARK, resolve(ROOT, "reference/[page].md"))).toBeUndefined();
    expect(transform("code", resolve(ROOT, "pages/cli/index.ts"))).toBeUndefined();
  });
});
