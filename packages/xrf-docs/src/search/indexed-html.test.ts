import { describe, expect, it } from "@jest/globals";
import { parse } from "node-html-parser";

import { toIndexedHtml } from "#/search/indexed-html";
import { toNameToken } from "#/search/search-name";

describe("toIndexedHtml", () => {
  it("keeps markup characters of the title, trail and text", () => {
    const document = parse(
      toIndexedHtml({
        path: "cli/level/build#dest",
        area: "CLI",
        title: "-d, --dest <dest>",
        parents: ["xrf-cli xray-level build", 'The "Options" & more'],
        text: "Path of <name>.",
      })
    );

    expect(document.querySelector("[data-pagefind-meta=title]")?.text).toBe("-d, --dest <dest>");
    expect(document.querySelector("[data-pagefind-meta=trail]")?.text).toBe(
      'CLI › xrf-cli xray-level build › The "Options" & more'
    );
    expect(document.querySelector("[data-pagefind-meta=text]")?.text).toBe("Path of <name>.");
    expect(document.querySelector("[data-pagefind-meta=names]")?.text.split(" ")).toContain(toNameToken("dest"));
  });

  it("names the area once under the page that has its name", () => {
    const document = parse(
      toIndexedHtml({
        path: "cli/#exit-codes",
        area: "CLI",
        title: "Exit codes",
        parents: ["CLI", "Automation"],
        text: "",
      })
    );

    expect(document.querySelector("[data-pagefind-meta=trail]")?.text).toBe("CLI › Automation");
  });
});
