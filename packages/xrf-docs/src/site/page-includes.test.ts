import { existsSync, readdirSync, readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";

import { describe, expect, it } from "@jest/globals";

const PAGES: string = resolve(__dirname, "../../pages");

describe("page includes", () => {
  // VitePress leaves an include of a missing file out of the page and builds on.
  it("name files that exist", () => {
    const pages: Array<string> = readdirSync(PAGES, { recursive: true, encoding: "utf8" }).filter((file) =>
      file.endsWith(".md")
    );

    const includes: Array<string> = pages.flatMap((page) => {
      const directory: string = dirname(join(PAGES, page));

      return [...readFileSync(join(PAGES, page), "utf8").matchAll(/<!--\s*@include:\s*([^\s#{]+)/g)].map((match) =>
        join(directory, match[1])
      );
    });

    expect(includes).not.toEqual([]);
    expect(includes.filter((file) => !existsSync(file))).toEqual([]);
  });
});
