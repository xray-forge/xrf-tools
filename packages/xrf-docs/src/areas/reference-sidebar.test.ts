import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { afterEach, beforeEach, describe, expect, it } from "@jest/globals";

import { readReferenceSidebar } from "#/areas/reference-sidebar";

describe("readReferenceSidebar", () => {
  let directory: string;

  beforeEach(() => {
    directory = mkdtempSync(join(tmpdir(), "reference-sidebar-"));
  });

  afterEach(() => {
    rmSync(directory, { recursive: true });
  });

  it("groups the pages by directory and links the group to its first page", () => {
    for (const file of [
      "level/index.md",
      "level/verify.md",
      "level/build-all.md",
      "level/build.md",
      "archive/index.md",
      "shared-options.md",
    ]) {
      mkdirSync(join(directory, file, ".."), { recursive: true });
      writeFileSync(join(directory, file), "");
    }

    expect(readReferenceSidebar(directory, "/cli/")).toEqual([
      { text: "archive", link: "/cli/archive/", collapsed: true, items: [] },
      {
        text: "level",
        link: "/cli/level/",
        collapsed: true,
        items: [
          { text: "build", link: "/cli/level/build" },
          { text: "build-all", link: "/cli/level/build-all" },
          { text: "verify", link: "/cli/level/verify" },
        ],
      },
    ]);
  });
});
