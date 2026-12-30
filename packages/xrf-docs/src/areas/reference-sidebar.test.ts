import { describe, expect, it } from "@jest/globals";

import { createSidebar } from "#/areas/reference-sidebar";

describe("createSidebar", () => {
  const pages: Array<string> = [
    "cli/xray-level/index",
    "cli/xray-level/verify",
    "cli/xray-level/build-all",
    "cli/xray-level/build",
    "cli/archive/index",
    "cli/shared-options",
    "game/settings/index",
    "game/settings/window",
    "game/settings/audio",
    "game/settings/view/index",
    "game/settings/view/shadows",
  ];

  it("groups the pages by directory and links the group to its first page", () => {
    expect(
      createSidebar([{ text: "Commands", reference: { directory: "cli", omit: ["shared-options"] } }], pages)
    ).toEqual([
      {
        text: "Commands",
        items: [
          { text: "archive", link: "/cli/archive/", collapsed: true, items: [] },
          {
            text: "xray-level",
            link: "/cli/xray-level/",
            collapsed: true,
            items: [
              { text: "build", link: "/cli/xray-level/build" },
              { text: "build-all", link: "/cli/xray-level/build-all" },
              { text: "verify", link: "/cli/xray-level/verify" },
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
            items: [{ text: "Settings", items: [overview], reference: { directory: "game/settings" } }],
          },
        ],
        pages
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
