import { describe, expect, it } from "@jest/globals";

import { readSearchRecords } from "#/search/search-record";
import { createSitePage, type ISitePage } from "#/site/site-page";

// Markup of a rendered page: every heading ends in a link holding a zero-width space.
function heading(level: number, id: string, title: string): string {
  return `<h${level} id="${id}">${title} <a class="header-anchor" href="#${id}">\u200B</a></h${level}>`;
}

describe("readSearchRecords", () => {
  it("splits a page into its headings with their parents and text", () => {
    const html: string = `<nav>Menu</nav><div class="vp-doc"><div>
      ${heading(1, "build", "<code>xrf-cli xray-level build</code>")}
      <p>Writes a level.</p>
      <div class="language-txt"><button>Copy</button><span class="lang">txt</span><pre><code>level build</code></pre></div>
      ${heading(2, "options", "Options")}
      ${heading(3, "dest", "<code>-d, --dest &lt;dest&gt;</code>")}
      <p>Path to write.</p>
      <table><thead><tr><th>Value</th></tr></thead><tbody><tr><td>one</td><td>two</td></tr><tr><td><a href="#examples">Examples</a></td><td>three</td></tr></tbody></table>
      <div class="warning"><p>Replaces files.</p></div>
      <details><summary>Template</summary><pre><code>one = two</code></pre></details>
      ${heading(2, "examples", "Examples")}
    </div></div>`;

    const page: ISitePage = createSitePage("cli/level/build.html", html);

    expect(readSearchRecords(page)).toEqual([
      {
        path: "cli/level/build",
        area: "CLI",
        title: "xrf-cli xray-level build",
        parents: [],
        text: "Writes a level. level build",
      },
      {
        path: "cli/level/build#dest",
        area: "CLI",
        title: "-d, --dest <dest>",
        parents: ["xrf-cli xray-level build", "Options"],
        text: "Path to write. one two Replaces files. Template",
      },
      {
        path: "cli/level/build#examples",
        area: "CLI",
        title: "Examples",
        parents: ["xrf-cli xray-level build"],
        text: "",
      },
    ]);
    // The page itself stays as it was.
    expect(page.document.toString()).toBe(html);
  });

  it("has nothing for a page outside every area", () => {
    const html: string = `<div class="vp-doc">${heading(1, "home", "Home")}</div>`;

    expect(readSearchRecords(createSitePage("index.html", html))).toEqual([]);
  });
});
