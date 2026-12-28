import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { afterEach, beforeEach, describe, expect, it } from "@jest/globals";

import { createSidebar } from "#/areas/reference-sidebar";

describe("createSidebar", () => {
  let root: string;

  beforeEach(() => {
    root = mkdtempSync(join(tmpdir(), "reference-sidebar-"));

    for (const file of [
      "cli/level/index.md",
      "cli/level/verify.md",
      "cli/level/build-all.md",
      "cli/level/build.md",
      "cli/archive/index.md",
      "cli/shared-options.md",
      "game/settings/index.md",
      "game/settings/window.md",
      "game/settings/audio.md",
      "game/settings/view/index.md",
      "game/settings/view/shadows.md",
    ]) {
      mkdirSync(join(root, file, ".."), { recursive: true });
      writeFileSync(join(root, file), "");
    }
  });

  afterEach(() => {
    rmSync(root, { recursive: true });
  });

  it("groups the pages by directory and links the group to its first page", () => {
    expect(
      createSidebar([{ text: "Commands", generated: { directory: "cli", omit: ["shared-options"] } }], root)
    ).toEqual([
      {
        text: "Commands",
        items: [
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
        ],
      },
    ]);
  });

  it("lists the pages of a nested item after its own links", () => {
    const overview = { text: "Overview", link: "/game/" };

    expect(
      createSidebar(
        [
          {
            text: "Reference",
            items: [{ text: "Settings", items: [overview], generated: { directory: "game/settings" } }],
          },
        ],
        root
      )
    ).toEqual([
      {
        text: "Reference",
        items: [
          {
            text: "Settings",
            items: [
              overview,
              { text: "audio", link: "/game/settings/audio" },
              {
                text: "view",
                link: "/game/settings/view/",
                collapsed: true,
                items: [{ text: "shadows", link: "/game/settings/view/shadows" }],
              },
              { text: "window", link: "/game/settings/window" },
            ],
          },
        ],
      },
    ]);
  });
});
