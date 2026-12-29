import { resolve } from "node:path";

import { describe, expect, it } from "@jest/globals";

import { findCommandGuides, type ICliGuide, readGroupGuides } from "#/reference/cli/cli-guides";

const ROOT: string = resolve(__dirname, "../../..");

describe("readGroupGuides", () => {
  it("reads the guides a group's page links, in its order", () => {
    expect(readGroupGuides(ROOT, "archive").map(({ name, title }) => [name, title])).toEqual([
      ["open-archives", "Look into archives"],
      ["pack-archives", "Pack archives"],
      ["pack-patch", "Make a patch"],
      ["xrfdb-archives", "The .xrfdb format"],
    ]);
  });

  it("finds none for a group without a page written by hand", () => {
    expect(readGroupGuides(ROOT, "crash")).toEqual([]);
  });
});

describe("findCommandGuides", () => {
  function find(sources: Array<string>, command: string): Array<string> {
    const guides: Array<ICliGuide> = sources.map((source, index) => ({ name: `${index}`, title: "", source }));

    return findCommandGuides(guides, command).map(({ name }) => name);
  }

  it("keeps the guides that show the command", () => {
    expect(
      find(["Run `xrf-cli archive pack`.", "xrf-cli archive pack --path data", "Pack"], "xrf-cli archive pack")
    ).toEqual(["0", "1"]);
  });

  it("tells a command from one whose name starts with its own", () => {
    expect(find(["xrf-cli archive pack-patch --path data"], "xrf-cli archive pack")).toEqual([]);
  });
});
