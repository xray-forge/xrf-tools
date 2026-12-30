import { describe, expect, it } from "@jest/globals";

import { findBrokenLinks } from "#/site/broken-links";
import { createSitePage, type ISite } from "#/site/site-page";

function createSite(pages: Record<string, string>, files: Array<string> = []): ISite {
  return {
    pages: Object.entries(pages).map(([file, html]) => createSitePage(file, html)),
    files: new Set(files),
  };
}

describe("findBrokenLinks", () => {
  it("accepts pages, headings, files and other sites", () => {
    const site: ISite = createSite(
      {
        "cli/index.html": `
          <a href="/docs/cli/xray-level/build">page</a>
          <a href="xray-level/build#dest">heading of a relative page</a>
          <a href="#here">heading of this page</a><h2 id="here">Here</h2>
          <a href="https://example.com/missing">outside</a>
          <img src="/docs/mark.svg">
        `,
        "cli/xray-level/build.html": `<h3 id="dest">--dest</h3>`,
      },
      ["mark.svg"]
    );

    expect(findBrokenLinks(site, "/docs/")).toEqual([]);
  });

  it("reports a missing page, heading, image and video, and a path outside the site", () => {
    const site: ISite = createSite({
      "cli/index.html": `
        <a href="/docs/cli/none">page</a>
        <a href="/docs/game/#none">heading</a>
        <a href="/cli/">no base</a>
        <img src="/docs/none.png">
        <video src="/docs/none.mp4" poster="/docs/none.webp"></video>
      `,
      "game/index.html": "",
    });

    expect(findBrokenLinks(site, "/docs/")).toEqual([
      { page: "cli/", href: "/docs/cli/none", reason: "no such page or file" },
      { page: "cli/", href: "/docs/game/#none", reason: "no such heading" },
      { page: "cli/", href: "/cli/", reason: "outside /docs/" },
      { page: "cli/", href: "/docs/none.png", reason: "no such page or file" },
      { page: "cli/", href: "/docs/none.mp4", reason: "no such page or file" },
      { page: "cli/", href: "/docs/none.webp", reason: "no such page or file" },
    ]);
  });
});
